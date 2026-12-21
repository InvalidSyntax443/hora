use rusqlite::Connection;
use std::sync::mpsc;

use crate::errors::{self};
use crate::window::{Window, current_time};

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
            if self.current_window == app {
                continue;
            }

            self.previous_window = self.current_window;
            self.current_window = app;

            if let Err(e) = self.write_bd() {
                eprintln!("{}", e);
            }
        }
    }

    fn write_bd(&mut self) -> errors::Result<()> {
        let now_time = current_time();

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
