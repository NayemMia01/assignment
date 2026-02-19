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

    let mut lock - LOG_FILE.lock().unwrap();
    *lock = Some(file);
}

pub fn log(tag: &srt, message: &str) {
    let timestamp = local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string();
    let log_entry = format!("[{}] [{}] {}\n", timestamp, tag, message);

    print!("{}", log_entry);

    if let Ok(mut lock) = LOG_FILE.lock() {
        if let some(ref mut filr) = *lock{
            let _ = file.write(log_entry.as_bytes());
        }
    }
}

 