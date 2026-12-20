// Copyright 2026 The httpdate-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle/src/main.rs say how to read it.

use httpdate::{HttpDate, fmt_http_date, parse_http_date};
use std::io;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn number(data: &[u8], at: usize, len: usize) -> u64 {
    let mut n = 0;
    for i in 0..len {
        n |= (data[at + i] as u64) << (8 * i);
    }
    n
}

fn is_written(time: u64, nanos: u32, text: &[u8]) -> bool {
    let at = UNIX_EPOCH + Duration::new(time, nanos);
    let date = HttpDate::from(at);
    fmt_http_date(at).as_bytes() == text
        && format!("{}", date).as_bytes() == text
        && SystemTime::from(date) == UNIX_EPOCH + Duration::from_secs(time)
}

// What both functions give
fn is_read(text: &str, answer: Option<u64>) -> bool {
    let time = match parse_http_date(text) {
        Ok(time) => Some(time),
        Err(_) => None,
    };
    let date = match text.parse::<HttpDate>() {
        Ok(date) => Some(date),
        Err(_) => None,
    };
    match answer {
        Some(answer) => {
            let expected = UNIX_EPOCH + Duration::from_secs(answer);
            time == Some(expected) && date == Some(HttpDate::from(expected))
        }
        None => time.is_none() && date.is_none(),
    }
}

// No contract says this of the kind. tests/oracle checks that the Rust crate's error is the same.
fn is_other_error() -> bool {
    match parse_http_date("") {
        Ok(_) => false,
        Err(error) => {
            let error = io::Error::from(error);
            error.kind() == io::ErrorKind::Other && format!("{}", error) == "string contains no or an invalid date"
        }
    }
}

// Two dates have the order of their times.
fn is_ordered(one: u64, other: u64) -> bool {
    let date = |time: u64| HttpDate::from(UNIX_EPOCH + Duration::from_secs(time));
    date(one).cmp(&date(other)) == one.cmp(&other) && (date(one) == date(other)) == (one == other)
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    if !is_other_error() {
        failed += 1;
        println!("wrong: the error's kind or text");
    }
    let mut from = 0;
    let mut last = 0;
    while from < data.len() {
        let start = from;
        let kind = data[from];
        from += 1;
        if kind == b'd' {
            let days = number(&data, from, 4);
            from += 4;
            for day in 0..days {
                let time = day * 86_400 + day * 7919 % 86_400;
                let text = &data[from..from + 29];
                from += 29;
                let is_right = is_written(time, 0, text) && is_read(std::str::from_utf8(text).unwrap(), Some(time));
                if is_right {
                    passed += 1;
                } else {
                    failed += 1;
                    println!("wrong: day {}", day);
                }
            }
            continue;
        }
        let is_right = if kind == b't' {
            let time = number(&data, from, 8);
            let nanos = number(&data, from + 8, 4) as u32;
            let text = &data[from + 12..from + 41];
            let end = from + 42 + data[from + 41] as usize;
            let fields = &data[from + 42..end];
            from = end;
            let date = HttpDate::from(UNIX_EPOCH + Duration::new(time, nanos));
            let was = last;
            last = time;
            is_written(time, nanos, text) && format!("{:?}", date).as_bytes() == fields && is_ordered(was, time)
        } else {
            let end = from + 1 + data[from] as usize;
            let text = std::str::from_utf8(&data[from + 1..end]).unwrap();
            let answer = if data[end] == 1 { Some(number(&data, end + 1, 8)) } else { None };
            from = if data[end] == 1 { end + 9 } else { end + 1 };
            is_read(text, answer)
        };
        if is_right {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", start);
        }
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
