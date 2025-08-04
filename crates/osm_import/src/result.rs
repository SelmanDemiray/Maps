use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Core data error: {0}")]
    CoreData(#[from] core_data::Error),
    
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("OSM parsing error: {0}")]
    OsmParsing(String),
    
    #[error("Download failed: {0}")]
    Download(String),
    
    #[error("Diff application failed: {0}")]
    DiffApplication(String),
}

pub type Result<T> = std::result::Result<T, Error>;
