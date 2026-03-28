use thiserror::Error;

#[derive(Debug, Error)]
pub enum InternalErrors {
    #[error("Failed to bind to port.")]
    FailedToBindToPort,
}
