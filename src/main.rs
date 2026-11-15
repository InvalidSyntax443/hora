use crate::{
    app_actor::{App, AppActor},
    cli::get_storage_dir,
};
use niri_ipc::{Event, Response, socket::Socket};
use rusqlite::Connection;
use std::io::Error;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let base_directory = get_storage_dir()?;
    let conn = Connection::open(&base_directory).expect("Failed to connect the database");

    let _ = conn.execute(
        "CREATE TABLE Apps (
            app_id  VARCHAR(50),
            activity_date TEXT NOT NULL DEFAULT CURRENT_DATE,
            activity_time INTEGER,
            PRIMARY KEY (app_id, activity_date)
            )",
        (),
    );

    let (tx, rx) = mpsc::channel::<Option<App>>(100);
    let app_actor = AppActor::new(rx, base_directory);

    tokio::spawn(app_actor.run());

    let mut socket_event = Socket::connect()?;
    let mut socket_window = Socket::connect()?;

    socket_event
        .send(niri_ipc::Request::EventStream)?
        .expect("Failed to send message to the niri socket");
    let mut read_event = socket_event.read_events();

    loop {
        if let Ok(event) = read_event() {
            match event {
                Event::WindowFocusChanged { id: _ } => {
                    let response = socket_window
                        .send(niri_ipc::Request::FocusedWindow)?
                        .expect("Failed to send message to the niri socket");
                    let Response::FocusedWindow(window) = response else {
                        panic!("unexpected response: expected FocusedWindow")
                    };
                    if let Some(window) = window {
                        let app = App::new(window);
                        if tx.send(app).await.is_err() {
                            eprintln!("Sender error")
                        };
                    } else {
                        if tx.send(None).await.is_err() {
                            eprintln!("Sender error")
                        };
                    }
                }
                Event::WindowOpenedOrChanged { window } => {
                    let app = App::new(window);
                    if tx.send(app).await.is_err() {
                        eprintln!("Sender error")
                    };
                }
                _ => {}
            }
        }
    }
}

mod app_actor;
mod cli;
