use std::{io, result, time::SystemTimeError};

use thiserror::Error;

pub type Result<T> = result::Result<T, TrackerErrors>;
#[derive(Debug, Error)]
pub enum TrackerErrors {
    #[error("Io error: {0}")]
    Io(#[from] io::Error),
    #[error("Json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Sql error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("Time has gone into reverse.")]
    Time(#[from] SystemTimeError),
    #[error("Could not determine the user's home directory")]
    HomeDir,
    #[error("ENV not found; are you sure that Niri or Umbriel is running?")]
    Env,
}
