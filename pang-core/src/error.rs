use thiserror::Error;

#[derive(Error, Debug)]
pub enum PangError {
    #[error("Protected system path: {0}")]
    SystemPathProtected(String),

    #[error("Path traversal attack detection: {0}")]
    PathTraversal(String),

    #[error("Symbolic links point to protected paths: {0} -> {1}")]
    SymlinkPointsToProtected(String, String),

    #[error("Path does not exist: {0}")]
    PathNotFound(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
