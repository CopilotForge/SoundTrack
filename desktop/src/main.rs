#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod audio;
#[cfg(windows)]
mod host;
#[cfg(windows)]
mod ipc;
#[cfg(windows)]
mod language;
#[cfg(windows)]
mod model;
#[cfg(windows)]
mod platform;
#[cfg(windows)]
mod service;
#[cfg(windows)]
mod store;
#[cfg(windows)]
mod ui;

#[cfg(windows)]
fn main() {
  if let Err(error) = host::run() {
    host::show_error(&error);
    std::process::exit(1);
  }
}

#[cfg(not(windows))]
fn main() {
  eprintln!("SoundTrack requires Windows.");
}
