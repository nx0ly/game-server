use thiserror::Error;

mod internal_errors;
mod net_errors;

use internal_errors::InternalErrors;

#[derive(Debug, Error)]
pub enum Errors {
    #[error("Internal server error: {0}")]
    InternalErrors(#[from] InternalErrors),

    #[error("IO Error: {0}")]
    IOError(#[from] std::io::Error),
}
