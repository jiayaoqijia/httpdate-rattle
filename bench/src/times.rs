// Copyright 2026 The httpdate-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the library. This file also compiles against the Rust crate `httpdate`, with which it compares: see README.md.

use httpdate::{HttpDate, fmt_http_date, parse_http_date};
use std::fmt::Write;
use std::hint::black_box;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Random {
    state: u64,
}

impl Random {
    fn below(&mut self, end: u64) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 20) % end
    }
}

// Where a date is written without an allocation.
struct Buffer {
    bytes: [u8; 64],
    len: usize,
}

impl Write for Buffer {
    #[inline]
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.len + text.len();
        if end > 64 {
            return Err(std::fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

const COUNT: usize = 1024;
const RUNS: usize = 200;
const ROUNDS: usize = 10;

// `best` is the time of all rounds together.
fn report(name: &str, input: &str, best: u64) {
    let each = best * 1000 / (ROUNDS * COUNT) as u64;
    println!("{:<16} {:<9} {:>3}.{:03} ns", name, input, each / 1000, each % 1000);
}

fn parse(name: &str, input: &str, texts: &[String]) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            for text in black_box(texts) {
                black_box(parse_http_date(text).is_ok());
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, input, best);
}

fn all_of(input: &str, times: &[SystemTime]) {
    let mut imf: Vec<String> = Vec::new();
    let mut rfc850: Vec<String> = Vec::new();
    let mut asctime: Vec<String> = Vec::new();
    for time in times {
        let text = fmt_http_date(*time);
        let name = match &text[..3] {
            "Mon" => "Monday",
            "Tue" => "Tuesday",
            "Wed" => "Wednesday",
            "Thu" => "Thursday",
            "Fri" => "Friday",
            "Sat" => "Saturday",
            _ => "Sunday",
        };
        rfc850.push(format!("{}, {}-{}-{} {} GMT", name, &text[5..7], &text[8..11], &text[14..16], &text[17..25]));
        asctime.push(format!("{} {} {} {} {}", &text[..3], &text[8..11], &text[5..7], &text[17..25], &text[12..16]));
        imf.push(text);
    }
    parse("parse IMF-fixdate", input, &imf);
    parse("parse RFC 850", input, &rfc850);
    parse("parse asctime", input, &asctime);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            for time in black_box(times) {
                black_box(fmt_http_date(*time).len());
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("fmt_http_date", input, best);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            for time in black_box(times) {
                let mut buffer = Buffer { bytes: [0; 64], len: 0 };
                let _ = write!(buffer, "{}", HttpDate::from(*time));
                black_box(&buffer.bytes);
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("write!", input, best);
}

pub fn all() {
    // The example of RFC 9110, and dates from 1970 to 2069.
    let one = UNIX_EPOCH + Duration::from_secs(784_111_777);
    all_of("one", &vec![one; COUNT]);
    let mut random = Random { state: 20261220 };
    let mut times: Vec<SystemTime> = Vec::new();
    for _ in 0..COUNT {
        times.push(UNIX_EPOCH + Duration::from_secs(random.below(3_155_760_000)));
    }
    all_of("random", &times);
}
