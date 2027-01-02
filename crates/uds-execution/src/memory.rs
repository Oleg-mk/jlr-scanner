//! A read of a module's memory at places the library declares (`ADR-0067`).
//!
//! An ordinary read names an identifier, and the module's own list says what
//! it is. A read by address names a place, which means one thing in one
//! version of the module's software and something else in the next. So the
//! places come from the loaded data alone, by the name of the software the
//! module itself has given; they are a few, of a few bytes each; and the
//! reading has a type of its own, which the ordinary read path refuses. Nothing
//! of it writes.

use crate::{
    compile_route, DiagnosticTargetIdentity, ExecutionError, PreparationError,
    PreparedUdsTransaction, TransactionSafetyClass,
};
use diagnostic_environment::DiagnosticEnvironmentResolution;
use uds::{NegativeResponse, TypedDiagnosticResult, UdsError, UdsRequest, UdsResponse};

/// The capability such a reading carries: this product's own name for it.
/// Nothing in the knowledge base claims a module answers it.
pub const READ_MEMORY_CAPABILITY: &str = "uds.service23.read_memory_by_address.read_only";

/// So many places one reading may have, and so many bytes one place.
const PLACES_AT_MOST: usize = 4;
const BYTES_AT_MOST: u8 = 4;

/// One place in a module's memory, as the loaded data declares it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryPlace {
    address: u32,
    size: u8,
}

impl MemoryPlace {
    /// The only way to have one: the address as the data writes it, `0x` and
    /// four bytes in full, and how many bytes are there. A shorter number is
    /// refused: it could be one that lost a digit on its way.
    pub fn declared(address: &str, size: u8) -> Result<Self, PreparationError> {
        let refused = || PreparationError::InvalidMemoryPlace {
            address: address.to_string(),
            size,
        };
        let digits = address.strip_prefix("0x").ok_or_else(refused)?;
        let is_whole = digits.len() == 8 && digits.bytes().all(|one| one.is_ascii_hexdigit());
        if !is_whole || !(1..=BYTES_AT_MOST).contains(&size) {
            return Err(refused());
        }
        let address = u32::from_str_radix(digits, 16).map_err(|_| refused())?;
        Ok(Self { address, size })
    }

    fn request(self) -> UdsRequest {
        UdsRequest::read_memory_by_address(self.address, self.size)
    }
}

/// The steps of one reading, in the order they are asked. The two sessions are
/// the live path's own requests: a module answers a read by address only in the
/// extended one, and is left in the one it was found in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryReadStep {
    OpenSession,
    /// One of the places, by its turn.
    Place(usize),
    CloseSession,
}

impl MemoryReadStep {
    /// The step's name in the record of the session.
    pub fn name(self) -> &'static str {
        match self {
            Self::OpenSession => "OPEN_SESSION",
            Self::Place(_) => "READ_MEMORY",
            Self::CloseSession => "CLOSE_SESSION",
        }
    }
}

/// One reading of a module's memory, compiled from the module's resolved plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedMemoryRead {
    transaction: PreparedUdsTransaction,
    places: Vec<UdsRequest>,
}

impl PreparedMemoryRead {
    /// The module's route, with the read of the first place as its request.
    pub fn transaction(&self) -> &PreparedUdsTransaction {
        &self.transaction
    }

    /// Every step of it, in order.
    pub fn steps(&self) -> Vec<MemoryReadStep> {
        let places = (0..self.places.len()).map(MemoryReadStep::Place);
        std::iter::once(MemoryReadStep::OpenSession)
            .chain(places)
            .chain([MemoryReadStep::CloseSession])
            .collect()
    }

    /// The request of a step, where this crate makes it.
    pub fn payload(&self, step: MemoryReadStep) -> Option<&[u8]> {
        self.request(step).map(UdsRequest::as_bytes)
    }

    fn request(&self, step: MemoryReadStep) -> Option<&UdsRequest> {
        match step {
            MemoryReadStep::Place(turn) => self.places.get(turn),
            MemoryReadStep::OpenSession | MemoryReadStep::CloseSession => None,
        }
    }
}

/// Compile a reading of these places against the module's RESOLVED plan, the
/// one its ordinary reads go by.
pub fn prepare_memory_read(
    resolution: &DiagnosticEnvironmentResolution,
    target: DiagnosticTargetIdentity,
    places: &[MemoryPlace],
) -> Result<PreparedMemoryRead, PreparationError> {
    let requests: Vec<UdsRequest> = places.iter().map(|place| place.request()).collect();
    let Some(first) = requests
        .first()
        .filter(|_| requests.len() <= PLACES_AT_MOST)
    else {
        return Err(PreparationError::MemoryPlacesOutOfBounds(requests.len()));
    };
    let route = compile_route(resolution, target, None)?;
    Ok(PreparedMemoryRead {
        transaction: route.into_transaction(
            TransactionSafetyClass::ReadOnly,
            READ_MEMORY_CAPABILITY.to_string(),
            first.clone(),
            None,
        ),
        places: requests,
    })
}

/// What one step of such a reading answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemoryAnswer {
    /// The module took the session asked for.
    Done,
    Bytes(Vec<u8>),
    Negative(NegativeResponse),
}

/// Decode one complete answer by the step it answers.
pub fn decode_memory_answer(
    read: &PreparedMemoryRead,
    step: MemoryReadStep,
    payload: &[u8],
) -> Result<MemoryAnswer, ExecutionError> {
    let Some(request) = read.request(step) else {
        return match (step, uds::parse_message(payload)?) {
            (MemoryReadStep::Place(_), _) => {
                Err(ExecutionError::Uds(UdsError::CorrelationMismatch))
            }
            (_, UdsResponse::Positive(_)) => Ok(MemoryAnswer::Done),
            (_, UdsResponse::Negative(negative)) => Ok(MemoryAnswer::Negative(negative)),
        };
    };
    match uds::typed_result(request, uds::parse_response(request, payload)?)? {
        TypedDiagnosticResult::ReadMemoryByAddress { data } => Ok(MemoryAnswer::Bytes(data)),
        TypedDiagnosticResult::Negative(negative) => Ok(MemoryAnswer::Negative(negative)),
        _ => Err(ExecutionError::Uds(UdsError::CorrelationMismatch)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_taken_whole_as_the_data_writes_it_or_not_at_all() {
        let place = MemoryPlace::declared("0xA0123456", 2).unwrap();
        assert_eq!(
            place.request().as_bytes(),
            [0x23, 0x14, 0xA0, 0x12, 0x34, 0x56, 2]
        );
        for wrong in [
            "A0123456",
            "0xA012345",
            "0xA01234567",
            "0xA012345G",
            "0x+A012345",
            " 0xA0123456",
            "",
        ] {
            assert!(MemoryPlace::declared(wrong, 2).is_err(), "{wrong:?}");
        }
        for size in [0, 5, 255] {
            assert!(MemoryPlace::declared("0xA0123456", size).is_err());
        }
    }
}
