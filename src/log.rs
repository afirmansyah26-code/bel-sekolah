//! Log riwayat bel: disimpan di memori + ditambahkan ke `data/bel.log`.

use chrono::Local;
use std::fs::OpenOptions;
use std::io::Write;

pub fn append(line: &str) {
    let stamped = format!("{} {}", Local::now().format("%Y-%m-%d %H:%M:%S"), line);
    let _ = OpenOptions::new()
        .create(true)
        .append(true)
        .open("data/bel.log")
        .and_then(|mut f| writeln!(f, "{stamped}"));
}
