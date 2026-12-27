//! ISO 14229-1 ReadDTCInformation decoding for the reports the application
//! reads: the codes by their status, and what a module keeps of one of them
//! (`ADR-0052`). Decoding only: the outbound surface stays the narrow
//! constructor in the crate root.

use crate::UdsError;

/// ReadDTCInformation sub-function `reportDTCByStatusMask`.
pub const SUB_FUNCTION_REPORT_DTC_BY_STATUS_MASK: u8 = 0x02;
/// ReadDTCInformation sub-function `reportDTCSnapshotRecordByDTCNumber`: the
/// readings a module wrote down when it set one code.
pub const SUB_FUNCTION_REPORT_DTC_SNAPSHOT: u8 = 0x04;
/// ReadDTCInformation sub-function `reportDTCExtDataRecordByDTCNumber`: the
/// counters a module keeps of one code.
pub const SUB_FUNCTION_REPORT_DTC_EXTENDED_DATA: u8 = 0x06;
/// Every record the module keeps of the code, not one by its number.
pub const ALL_DTC_RECORDS: u8 = 0xFF;

/// One DTC as the module reports it: the three-byte code and its status byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DtcRecord {
    pub code: [u8; 3],
    pub status: u8,
}

impl DtcRecord {
    /// The SAE J2012 five-character code carried by the high and middle
    /// bytes, such as `P0301`.
    pub fn j2012_code(&self) -> String {
        let system = match self.code[0] >> 6 {
            0 => 'P',
            1 => 'C',
            2 => 'B',
            _ => 'U',
        };
        format!(
            "{system}{}{:X}{:02X}",
            (self.code[0] >> 4) & 0x3,
            self.code[0] & 0xF,
            self.code[1]
        )
    }

    /// The low byte: the failure type byte of ISO 14229-1 / SAE J2012-DA.
    pub fn failure_type_byte(&self) -> u8 {
        self.code[2]
    }

    /// Code and failure type together, as `P0301-00`.
    pub fn code_with_failure_type(&self) -> String {
        format!("{}-{:02X}", self.j2012_code(), self.code[2])
    }
}

/// Positive response to `reportDTCByStatusMask`, after the sub-function byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DtcStatusReport {
    pub status_availability_mask: u8,
    pub records: Vec<DtcRecord>,
}

/// Decode the data that follows the sub-function byte of a positive
/// `reportDTCByStatusMask` response: one availability mask, then four bytes
/// per DTC. A trailing partial record is malformed, not truncated silently.
pub fn decode_dtc_by_status_mask(data: &[u8]) -> Result<DtcStatusReport, UdsError> {
    let (&status_availability_mask, rest) = data
        .split_first()
        .ok_or(UdsError::MalformedPositiveResponse)?;
    if rest.len() % 4 != 0 {
        return Err(UdsError::MalformedPositiveResponse);
    }
    let records = rest
        .chunks_exact(4)
        .map(|chunk| DtcRecord {
            code: [chunk[0], chunk[1], chunk[2]],
            status: chunk[3],
        })
        .collect();
    Ok(DtcStatusReport {
        status_availability_mask,
        records,
    })
}

/// What a module keeps of one code: the code with its status, and the records
/// as the module wrote them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DtcRecords {
    pub dtc: DtcRecord,
    pub data: Vec<u8>,
}

/// Decode the data that follows the sub-function byte of a positive response
/// about one code: the code, its status, then the records.
pub fn decode_dtc_records(data: &[u8]) -> Result<DtcRecords, UdsError> {
    let [high, middle, low, status, records @ ..] = data else {
        return Err(UdsError::MalformedPositiveResponse);
    };
    Ok(DtcRecords {
        dtc: DtcRecord {
            code: [*high, *middle, *low],
            status: *status,
        },
        data: records.to_vec(),
    })
}

/// One reading of a snapshot record: an identifier and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotReading {
    pub identifier: u16,
    pub data: Vec<u8>,
}

/// One record of a snapshot, by the number the module gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotRecord {
    pub number: u8,
    pub readings: Vec<SnapshotReading>,
}

/// The records of a snapshot, and the bytes that could not be told apart:
/// none, or all from the reading the telling ended at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub records: Vec<SnapshotRecord>,
    pub unread: Vec<u8>,
}

/// The records of a snapshot: each is its number, how many readings it holds,
/// and the readings one after another. No length is written with them, so
/// `length_of` says how many bytes an identifier's reading takes; one it does
/// not know, or one the answer is too short for, ends the telling, and what
/// was told apart before it stays.
pub fn snapshot_records(data: &[u8], length_of: impl Fn(u16) -> Option<usize>) -> Snapshot {
    let mut records: Vec<SnapshotRecord> = Vec::new();
    let mut rest = data;
    while let [number, count, readings @ ..] = rest {
        rest = readings;
        let mut record = SnapshotRecord {
            number: *number,
            readings: Vec::new(),
        };
        for _ in 0..*count {
            let reading = match rest {
                [high, low, bytes @ ..] => {
                    let identifier = u16::from_be_bytes([*high, *low]);
                    length_of(identifier)
                        .filter(|length| *length > 0 && *length <= bytes.len())
                        .map(|length| (identifier, bytes.split_at(length)))
                }
                _ => None,
            };
            let Some((identifier, (its, after))) = reading else {
                records.push(record);
                return Snapshot {
                    records,
                    unread: rest.to_vec(),
                };
            };
            record.readings.push(SnapshotReading {
                identifier,
                data: its.to_vec(),
            });
            rest = after;
        }
        records.push(record);
    }
    Snapshot {
        records,
        unread: rest.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lengths as a catalogue would say them.
    fn length_of(identifier: u16) -> Option<usize> {
        match identifier {
            0x1000 => Some(4),
            0x1001 => Some(3),
            0x1002 => Some(1),
            _ => None,
        }
    }

    /// ADR-0052: two records of two readings, and one with none.
    #[test]
    fn a_snapshot_is_told_apart_by_the_lengths_it_is_given() {
        let answer = [
            0x90, 0x12, 0x11, 0x2F, 0x00, 0x02, 0x10, 0x00, 0x00, 0x01, 0x02, 0x03, 0x10, 0x01,
            0x01, 0x4B, 0x7E, 0x01, 0x01, 0x10, 0x02, 0x34, 0x10, 0x00,
        ];
        let records = decode_dtc_records(&answer).unwrap();
        assert_eq!(records.dtc.code_with_failure_type(), "B1012-11");
        assert_eq!(records.dtc.status, 0x2F);
        let snapshot = snapshot_records(&records.data, length_of);
        assert!(snapshot.unread.is_empty());
        let told: Vec<_> = snapshot
            .records
            .iter()
            .map(|record| {
                (
                    record.number,
                    record
                        .readings
                        .iter()
                        .map(|reading| (reading.identifier, reading.data.len()))
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        assert_eq!(
            told,
            [
                (0x00, vec![(0x1000, 4), (0x1001, 3)]),
                (0x01, vec![(0x1002, 1)]),
                (0x10, vec![]),
            ]
        );
        assert_eq!(
            snapshot.records[0].readings[1].data,
            [0x01, 0x4B, 0x7E],
            "the bytes stay as they came"
        );
    }

    #[test]
    fn a_reading_nobody_describes_ends_the_telling_and_keeps_what_was_told() {
        // 0x1003 is in no list; the last reading below has one byte of three.
        let unknown = [0x00, 0x03, 0x10, 0x02, 0x34, 0x10, 0x03, 0xAA, 0xBB, 0x10];
        let snapshot = snapshot_records(&unknown, length_of);
        assert_eq!(snapshot.unread, [0x10, 0x03, 0xAA, 0xBB, 0x10]);
        assert_eq!(snapshot.records.len(), 1);
        assert_eq!(snapshot.records[0].readings.len(), 1);

        let short = [0x00, 0x02, 0x10, 0x02, 0x34, 0x10, 0x01, 0x01];
        let snapshot = snapshot_records(&short, length_of);
        assert_eq!(snapshot.unread, [0x10, 0x01, 0x01]);
        assert_eq!(snapshot.records[0].readings.len(), 1);
    }

    #[test]
    fn a_module_that_keeps_nothing_of_a_code_says_only_the_code() {
        let records = decode_dtc_records(&[0x90, 0x12, 0x11, 0x2F]).unwrap();
        assert!(records.data.is_empty());
        assert_eq!(
            snapshot_records(&records.data, length_of),
            Snapshot {
                records: Vec::new(),
                unread: Vec::new(),
            }
        );
        assert_eq!(
            decode_dtc_records(&[0x90, 0x12, 0x11]),
            Err(UdsError::MalformedPositiveResponse)
        );
    }

    #[test]
    fn decodes_codes_across_all_four_systems() {
        let report = decode_dtc_by_status_mask(&[
            0xFF, 0x03, 0x01, 0x00, 0x08, 0x41, 0x23, 0x45, 0x2F, 0x9A, 0xBC, 0xDE, 0x01, 0xC1,
            0x00, 0x00, 0x04,
        ])
        .unwrap();
        assert_eq!(report.status_availability_mask, 0xFF);
        let codes: Vec<_> = report
            .records
            .iter()
            .map(DtcRecord::code_with_failure_type)
            .collect();
        assert_eq!(codes, ["P0301-00", "C0123-45", "B1ABC-DE", "U0100-00"]);
        assert_eq!(report.records[0].status, 0x08);
        assert_eq!(report.records[3].failure_type_byte(), 0x00);
    }

    #[test]
    fn an_empty_report_has_a_mask_and_no_records() {
        let report = decode_dtc_by_status_mask(&[0x09]).unwrap();
        assert_eq!(report.status_availability_mask, 0x09);
        assert!(report.records.is_empty());
    }

    #[test]
    fn partial_records_and_missing_masks_are_malformed() {
        assert_eq!(
            decode_dtc_by_status_mask(&[]),
            Err(UdsError::MalformedPositiveResponse)
        );
        assert_eq!(
            decode_dtc_by_status_mask(&[0xFF, 0x03, 0x01, 0x00]),
            Err(UdsError::MalformedPositiveResponse)
        );
    }
}
