//! A request of a run that asks one module by its own protocol and another
//! time by the standard's: one run holds both kinds (`ADR-0059`, `ADR-0062`).

use app_contracts::DiagnosticError;
use diagnostic_execution::PreparedDiagnosticTransaction;
use mongoose_jlr::{MongooseJ1979ReadResult, MongooseUdsReadResult};
use uds_execution::PreparedUdsTransaction;

#[derive(Clone)]
pub enum EitherRequest {
    Module(PreparedUdsTransaction),
    Standard(PreparedDiagnosticTransaction),
}

/// What came of it, in the same two kinds.
pub enum EitherResult {
    Module(Result<MongooseUdsReadResult, DiagnosticError>),
    Standard(Result<MongooseJ1979ReadResult, DiagnosticError>),
}
