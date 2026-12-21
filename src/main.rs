use crate::{
    cli::get_storage_dir,
    database::AppActor,
    socket::{Event, WindowManager},
    window::Window,
};
use rusqlite::Connection;
use std::{
    sync::mpsc::{self, Sender},
    thread,
};

const UMBRIEL_REQ: &str = "{ \"cmd\": \"subscribe\", \"events\": [\"windows\"] }\n";
const NIRI_REQ: &str = "\"EventStream\"\n";

fn main() -> errors::Result<()> {
    let base_directory = get_storage_dir()?;
    let conn = Connection::open(&base_directory)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS Apps (
                app_id  VARCHAR(50),
                activity_date TEXT NOT NULL DEFAULT CURRENT_DATE,
                activity_time INTEGER,
                PRIMARY KEY (app_id, activity_date))",
        (),
    )?;

    let (tx, rx) = mpsc::channel::<Option<Window>>();
    let app_actor = AppActor::new(rx, conn);
    thread::spawn(move || app_actor.run());
    run(tx)
}

fn run(tx: Sender<Option<Window>>) -> errors::Result<()> {
    let mut socket = socket::Socket::connect()?;
    let req = match socket.wm {
        WindowManager::Niri => NIRI_REQ,
        WindowManager::Umbriel => UMBRIEL_REQ,
    };
    socket.send(req)?;
    let mut event = socket.read_events();
    loop {
        if let Ok(event) = event() {
            let window: Option<Window> = match event {
                Event::WindowFocusChanged { id } => {
                    if id.is_some() {
                        Some(Window::get_niri_window()?)
                    } else {
                        None
                    }
                }
                Event::WindowOpenedOrChanged { window } => Some(window),
                Event::data(windows) => Window::from_vec(windows),
            };
            tx.send(window).unwrap();
        }
    }
}

mod cli;
mod database;
mod errors;
mod socket;
mod window;
