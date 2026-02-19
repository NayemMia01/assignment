use chrono::local;
use std::fs::OpenOptions;
use std::io::write;
use std::sync::mutex;

static LOG_FILE: mutex<Options<std::fs::File>> = mutes::new(None);

pub fn init_logger() {
    let file = OpenOptions::new()
    .create(true)
    .append(true)
    .open("gsc_log.txt")
    .expect("Failed to open log file");

    
}


 