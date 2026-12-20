// A release build on Windows is a window and no console beside it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    prowlone_dx_shell::run();
}
