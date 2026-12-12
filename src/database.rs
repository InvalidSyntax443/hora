use rusqlite::Connection;
use serde::Deserialize;
use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::errors::{self};
use crate::socket::{GetDataWindow, Socket};

pub struct AppActor {
    receiver: mpsc::Receiver<Option<Window>>,
    current_window: Option<Window>,
    previous_window: Option<Window>,
    conn: Connection,
}

impl AppActor {
    pub fn new(rx: mpsc::Receiver<Option<Window>>, conn: Connection) -> Self {
        Self {
            receiver: rx,
            current_window: None,
            previous_window: None,
            conn,
        }
    }

    pub fn run(mut self) {
        while let Ok(app) = self.receiver.recv() {
            self.previous_window = self.current_window;
            self.current_window = app;

            if let Err(e) = self.write_bd() {
                eprintln!("{}", e);
            }
        }
    }

    fn write_bd(&mut self) -> errors::Result<()> {
        let now_time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

        if let Some(ref current) = self.current_window {
            self.conn.execute(
                "INSERT OR IGNORE INTO Apps (app_id, activity_time, activity_date) VALUES (?1, ?2, date('now', 'localtime'));",
                (&current.app_id, 0))?;
        }

        if let Some(ref previous) = self.previous_window {
            let time = now_time - previous.focus_time;
            self.conn.execute(
                "UPDATE Apps SET activity_time = activity_time + ?1 WHERE app_id = ?2 AND activity_date = date('now', 'localtime')",
                (time as i64, &previous.app_id),
            )?;
        }

        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct Window {
    app_id: String,
    _title: String,
    focus_time: u64,
}

impl Window {
    pub fn new(window: Option<impl GetDataWindow>) -> Option<Self> {
        if let Some(window) = window {
            let (app_id, _title) = window.get();
            let now_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|err| {
                    eprintln!("Time error: {err}");
                    None::<Window>
                })
                .ok()?
                .as_secs();
            Some(Self {
                app_id,
                _title,
                focus_time: now_time,
            })
        } else {
            None
        }
    }

    pub fn get_niri_window() -> errors::Result<Option<Self>> {
        let mut buf = Socket::connect()?.send("\"FocusedWindow\"\n")?;
        for _ in 0..2 {
            buf.drain(..buf.find(':').unwrap_or_default() + 1);
            buf.pop();
        }
        buf.pop();
        Ok(serde_json::from_str(&buf).ok())
    }
}
