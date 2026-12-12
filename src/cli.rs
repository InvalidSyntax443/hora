use clap::Parser;
use directories::ProjectDirs;
use std::{fs, path::PathBuf};

use crate::errors::{self, TrackerErrors::HomeDir};

const APP_NAME: &str = "hora";

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(short, long)]
    path: Option<PathBuf>,
    #[arg(short, long)]
    file_name: Option<String>,
}

pub fn get_storage_dir() -> errors::Result<PathBuf> {
    let user_path = Cli::parse().path;
    let file_name = Cli::parse().file_name.unwrap_or("database.db".to_owned());

    if let Some(path) = user_path {
        if let Some(par) = path.parent() {
            fs::create_dir_all(par)?;
        }
        if path.is_dir() {
            Ok(path.join(file_name))
        } else {
            Ok(path)
        }
    } else {
        let home_dir = ProjectDirs::from("", "", APP_NAME).ok_or(HomeDir)?;
        let data_dir = home_dir.data_dir().to_path_buf();
        fs::create_dir_all(&data_dir)?;
        Ok(data_dir.join(file_name))
    }
}
