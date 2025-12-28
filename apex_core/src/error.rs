use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApexError {
    #[error("Genetic error: {0}")]
    GeneticError(String),
    #[error("Cognitive error: {0}")]
    CognitiveError(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    SerializationError(String),
    #[error("Invalid state: {0}")]
    InvalidState(String),
}

pub type Result<T> = std::result::Result<T, ApexError>;
