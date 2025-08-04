use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Core data error: {0}")]
    CoreData(#[from] core_data::Error),
    
    #[error("Iced GUI error: {0}")]
    Iced(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Configuration error: {0}")]
    Config(String),
}

pub type Result<T> = std::result::Result<T, Error>;
