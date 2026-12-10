#![allow(dead_code)]

use std::collections::hash_map::RandomState;
use std::fs::{self, OpenOptions};
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Write};
use std::path::Path;
use std::str::FromStr;

pub fn random_u64() -> u64 {
    RandomState::new().build_hasher().finish()
}

pub fn read_num() -> u64 {
    loop {
        let mut buf = String::new();
        io::stdin()
            .read_line(&mut buf)
            .expect("Failed to read line");

        match buf.trim().parse() {
            Ok(n) => return n,
            Err(_) => println!("numbers only, try again"),
        }
    }
}

pub fn answer() -> String {
    read_line()
        .to_lowercase()
        .chars()
        .next()
        .map(|character| character.to_string())
        .unwrap_or_default()
}

pub fn read_line() -> String {
    read_line_trimmed().expect("Failed to read line")
}

fn read_line_trimmed() -> io::Result<String> {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    Ok(buf.trim().to_string())
}

pub fn read_file(path: impl AsRef<Path>) -> io::Result<String> {
    fs::read_to_string(path)
}

pub fn append_file(path: impl AsRef<Path>, contents: &str) -> io::Result<()> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(contents.as_bytes())
}

pub fn prompt(message: &str) -> io::Result<String> {
    let mut stdout = io::stdout();
    stdout.write_all(message.as_bytes())?;
    stdout.flush()?;
    read_line_trimmed()
}

pub fn confirm(message: &str) -> io::Result<bool> {
    loop {
        let response = prompt(&format!("{message} (y/n): "))?;
        if response.eq_ignore_ascii_case("y") || response.eq_ignore_ascii_case("yes") {
            return Ok(true);
        }
        if response.eq_ignore_ascii_case("n") || response.eq_ignore_ascii_case("no") {
            return Ok(false);
        }
        println!("Please answer yes or no.");
    }
}

pub fn read_value<T: FromStr>() -> io::Result<T> {
    loop {
        let input = prompt("")?;
        match input.parse() {
            Ok(value) => return Ok(value),
            Err(_) => println!("Invalid input, try again."),
        }
    }
}

pub fn save_file(name: &str, contents: &str) -> io::Result<()> {
    fs::write(name, contents)
}
