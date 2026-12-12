use serde::Deserialize;
use std::{
    env::vars_os,
    ffi::OsString,
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::Path,
};

use crate::{
    database::Window,
    errors::{self, TrackerErrors::Env},
};

const UMBRIEL_SOCKET: &str = "UMBRIEL_SOCKET";
const NIRI_SOCKET: &str = "NIRI_SOCKET";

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

    pub fn read_events(&mut self) -> impl FnMut() -> errors::Result<Option<Window>> {
        #[derive(Deserialize, Debug)]
        pub struct WindowRaw {
            app_id: String,
            title: String,
            focused: Option<bool>,
            visible: Option<bool>,
        }

        impl GetDataWindow for WindowRaw {
            fn get(self) -> (String, String) {
                (self.app_id, self.title)
            }
        }

        #[derive(Deserialize, Debug)]
        enum Event {
            WindowOpenedOrChanged { window: WindowRaw },
            WindowFocusChanged { id: Option<u64> },
            data(Vec<WindowRaw>),
        }

        let mut buf = String::new();
        move || {
            buf.clear();
            self.stream.read_line(&mut buf)?;
            if let Some(u) = buf.find(",\"event\":\"windows\"") {
                buf.replace_range(u..u + 18, "");
            }
            let event: Event = serde_json::from_str(&buf)?;
            match event {
                Event::WindowFocusChanged { id } => {
                    if id.is_some() {
                        Ok(Window::get_niri_window()?)
                    } else {
                        Ok(None)
                    }
                }
                Event::WindowOpenedOrChanged { window } => Ok(Window::new(Some(window))),
                Event::data(win) => {
                    let window: Option<WindowRaw> = win.into_iter().find_map(|w| {
                        if (w.focused, w.visible) == (Some(true), Some(true)) {
                            Some(w)
                        } else {
                            None
                        }
                    });
                    Ok(Window::new(window))
                }
            }
        }
    }
}

pub trait GetDataWindow {
    fn get(self) -> (String, String);
}
