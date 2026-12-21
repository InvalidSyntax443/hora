use serde::Deserialize;
use std::{
    env::vars_os,
    ffi::OsString,
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::Path,
};

use crate::{
    errors::{self, TrackerErrors::Env},
    window::Window,
};

const UMBRIEL_SOCKET: &str = "UMBRIEL_SOCKET";
const NIRI_SOCKET: &str = "NIRI_SOCKET";

#[derive(Deserialize, Debug)]
pub enum Event {
    WindowOpenedOrChanged { window: Window },
    WindowFocusChanged { id: Option<u64> },
    data(Vec<Window>),
}

pub enum WindowManager {
    Umbriel,
    Niri,
}

pub struct Socket {
    stream: BufReader<UnixStream>,
    pub wm: WindowManager,
}

impl Socket {
    pub fn connect() -> errors::Result<Self> {
        let (wm, path) = Self::get_var().ok_or(Env)?;
        let path: &Path = path.as_ref();

        let stream = BufReader::new(UnixStream::connect(path)?);
        Ok(Self { stream, wm })
    }

    fn get_var() -> Option<(WindowManager, OsString)> {
        for (key, value) in vars_os() {
            match key.to_str() {
                Some(UMBRIEL_SOCKET) => {
                    return Some((WindowManager::Umbriel, value));
                }
                Some(NIRI_SOCKET) => {
                    return Some((WindowManager::Niri, value));
                }
                Some(_) => {}
                None => {}
            }
        }
        None
    }

    pub fn send(&mut self, req: &str) -> io::Result<String> {
        let mut buf = String::new();
        self.stream.get_mut().write_all(req.as_bytes())?;
        self.stream.read_line(&mut buf)?;
        Ok(buf)
    }

    pub fn read_events(&mut self) -> impl FnMut() -> errors::Result<Event> {
        let mut buf = String::new();
        move || {
            buf.clear();
            self.stream.read_line(&mut buf)?;
            if let Some(u) = buf.find(",\"event\":\"windows\"") {
                buf.replace_range(u..u + 18, "");
            }
            let event: Event = serde_json::from_str(&buf)?;
            Ok(event)
        }
    }
}
