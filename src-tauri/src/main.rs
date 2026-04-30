// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use player_backend_rs::{audio_engine::{self, AudioCommand}, metadata};
use std::sync::{Mutex, mpsc};
use tauri::{State, Emitter};

// 1. Define a struct to hold the shared state
struct AudioState {
    tx_command: Mutex<Option<mpsc::Sender<AudioCommand>>>,
}

#[tauri::command]
fn play_song(
    song_path: String,
    state: State<'_, AudioState>,
    app_handle: tauri::AppHandle,
) -> String {
    // get path to song

    // create a channel to send commands and the progress
    let (tx_command, rx_command) = mpsc::channel();
    let (tx_progress, rx_progress) = mpsc::channel();

    // save the tx to the state
    *state.tx_command.lock().unwrap() = Some(tx_command);

    // init the audio engine
    audio_engine::init_engine(song_path.clone(), rx_command, tx_progress);

    // create a thread only for progress updates
    std::thread::spawn(move || {
        while let Ok((actual, total)) = rx_progress.recv() {
            // send the progress to the frontend
            let _ = app_handle.emit("progress_update", (actual, total));
        }
    });

    // return exit message
    format!("Playing song: {}", song_path)
}

// to send command from HTML
#[tauri::command]
fn audio_control(
    action: String,
    state: State<'_, AudioState>
) {
    // get the tx from the state
    let tx_guard = state.tx_command.lock().unwrap();

    if let Some(tx) = tx_guard.as_ref() {
        match action.as_str() {
            "pause" => { let _ = tx.send(AudioCommand::Pause); },
            "resume" => { let _ = tx.send(AudioCommand::Play); },
            "stop" => { let _ = tx.send(AudioCommand::Stop); },
            _ => { println!("Unknown action: {}", action); }
        }
    }
}

fn main() {
    tauri::Builder::default()
        // initialize the shared state
        .manage(AudioState {
            tx_command: Mutex::new(None)
        })
        .invoke_handler(
            tauri::generate_handler![play_song, audio_control]
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
