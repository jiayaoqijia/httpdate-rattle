// Copyright 2026 The httpdate-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `httpdate` 1.0.4.
//!
//! A case is a letter and what follows. All numbers have their lowest byte first. A time is its seconds since 1970, in
//! eight bytes.
//!
//! - `d`: a number of days in four bytes, and then for each day from 1 January 1970 on the 29 bytes that
//!   `fmt_http_date` gives for the second `day * 7919 % 86400` of that day.
//! - `t`: a time, the nanoseconds after it in four bytes, the 29 bytes of `fmt_http_date`, and then the length of what
//!   `{:?}` gives for the `HttpDate` in one byte, and that text.
//! - `p`: the length of a text in one byte, the text, and then a 1 and the time that `parse_http_date` gives, or a 0
//!   if that is an error.

use httpdate::{fmt_http_date, parse_http_date, HttpDate};
use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DAYS: u64 = 2_932_897;
const END: u64 = DAYS * 86_400;
const NAMES: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
}

fn at(time: u64, nanos: u32) -> SystemTime {
    UNIX_EPOCH + Duration::new(time, nanos)
}

impl Cases {
    fn put(&mut self, bytes: &[u8]) {
        self.out.write_all(bytes).unwrap();
    }

    fn time(&mut self, time: u64, nanos: u32) {
        let text = fmt_http_date(at(time, nanos));
        let fields = format!("{:?}", HttpDate::from(at(time, nanos)));
        self.put(b"t");
        self.put(&time.to_le_bytes());
        self.put(&nanos.to_le_bytes());
        self.put(text.as_bytes());
        self.put(&[fields.len() as u8]);
        self.put(fields.as_bytes());
    }

    fn text(&mut self, text: &str) {
        self.put(b"p");
        self.put(&[u8::try_from(text.len()).unwrap()]);
        self.put(text.as_bytes());
        let answer = parse_http_date(text);
        assert_eq!(answer.is_ok(), text.parse::<HttpDate>().is_ok());
        match answer {
            Ok(time) => {
                self.put(&[1]);
                self.put(&time.duration_since(UNIX_EPOCH).unwrap().as_secs().to_le_bytes());
            }
            Err(_) => self.put(&[0]),
        }
    }
}

/// The text in each format, with the day as two digits and, if it has only one, also after a space. The numbers may be
/// any at all.
fn formats(name: &str, y: u64, mo: &str, d: u64, h: u64, mi: u64, s: u64) -> [String; 4] {
    let short = &name[..3];
    let clock = format!("{h:02}:{mi:02}:{s:02}");
    [
        format!("{short}, {d:02} {mo} {y:04} {clock} GMT"),
        format!("{name}, {d:02}-{mo}-{:02} {clock} GMT", y % 100),
        format!("{short} {mo} {d:02} {clock} {y:04}"),
        format!("{short} {mo} {d:2} {clock} {y:04}"),
    ]
}

/// The four texts of a time.
fn texts(time: u64) -> [String; 4] {
    let text = fmt_http_date(at(time, 0));
    let name = NAMES.iter().find(|name| name[..3] == text[..3]).unwrap();
    let n = |from: usize, to: usize| text[from..to].parse::<u64>().unwrap();
    let all = formats(name, n(12, 16), &text[8..11], n(5, 7), n(17, 19), n(20, 22), n(23, 25));
    assert_eq!(all[0], text);
    all
}

/// The text with some change.
fn changed(random: &mut Random, text: &str) -> String {
    const CHARACTERS: [char; 32] = [
        ' ', '\t', '\n', '\u{b}', '\u{c}', '\r', '\u{1f}', '\u{85}', '\u{a0}', '\u{2003}', '0', '1', '2', '3', '5', '6',
        '7', '9', '/', ':', ',', '-', '+', 'G', 'M', 'T', 'a', 'J', 's', 'é', '٣', '\0',
    ];
    let mut text: Vec<char> = text.chars().collect();
    for _ in 0..random.below(2) + 1 {
        let i = random.below(text.len() as u64) as usize;
        let c = CHARACTERS[random.below(32) as usize];
        match random.below(6) {
            0 => drop(text.remove(i)),
            1 => text.insert(i, c),
            2 if i + 1 < text.len() => text.swap(i, i + 1),
            3 if text[i].is_lowercase() => text[i] = text[i].to_ascii_uppercase(),
            3 => text[i] = text[i].to_ascii_lowercase(),
            _ => text[i] = c,
        }
        if text.is_empty() {
            break;
        }
    }
    for _ in 0..random.below(3) {
        text.insert(0, CHARACTERS[random.below(10) as usize]);
    }
    for _ in 0..random.below(3) {
        text.push(CHARACTERS[random.below(10) as usize]);
    }
    text.into_iter().collect()
}

/// What README.md says of the crate
fn claims() {
    std::panic::set_hook(Box::new(|_| {}));
    for time in [UNIX_EPOCH - Duration::from_nanos(1), at(END, 0)] {
        assert!(std::panic::catch_unwind(|| fmt_http_date(time)).is_err());
        assert!(std::panic::catch_unwind(|| HttpDate::from(time)).is_err());
    }
    drop(std::panic::take_hook());
    let time = |text: &str| parse_http_date(text).ok().map(|time| fmt_http_date(time));
    assert_eq!(time("Monday, 06-Nov-94 08:49:37 GMT"), None);
    assert_eq!(time("Wed, 30 Feb 2000 00:00:00 GMT"), None);
    assert_eq!(time("Sat, 31 Dec 2016 23:59:60 GMT"), None);
    assert_eq!(time("sun, 06 nov 1994 08:49:37 gmt"), None);
    assert_eq!(time("Wednesday, 31-Dec-69 23:59:59 GMT"), None);
    assert_eq!(time("Tuesday, 31-Dec-69 23:59:59 GMT").unwrap(), "Tue, 31 Dec 2069 23:59:59 GMT");
    assert_eq!(time("Thursday, 01-Jan-70 00:00:00 GMT").unwrap(), "Thu, 01 Jan 1970 00:00:00 GMT");
    assert_eq!(time("\n Sun Nov 06 08:49:37 1994\t").unwrap(), "Sun, 06 Nov 1994 08:49:37 GMT");
    let error = std::io::Error::from(parse_http_date("").unwrap_err());
    assert_eq!(error.kind(), std::io::ErrorKind::Other);
    assert_eq!(error.to_string(), "string contains no or an invalid date");
}

fn main() {
    claims();
    let path = std::env::args().nth(1).expect("name the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()) };
    let mut random = Random { state: 1994 };

    // Every day that has a date, which the vector test also reads back
    cases.put(b"d");
    cases.put(&(DAYS as u32).to_le_bytes());
    for day in 0..DAYS {
        let time = day * 86_400 + day * 7919 % 86_400;
        let text = fmt_http_date(at(time, 0));
        assert_eq!(parse_http_date(&text).unwrap(), at(time, 0));
        cases.put(text.as_bytes());
    }

    // Times, with parts of a second
    for time in [0, 1, 59, 60, 3_599, 3_600, 86_399, 86_400, 784_111_777, 951_868_799, END - 1] {
        cases.time(time, 0);
        cases.time(time, 999_999_999);
    }
    for _ in 0..200_000 {
        let time = random.below(END);
        cases.time(time, random.below(1_000_000_000) as u32);
    }

    // Every day number, and every weekday, in some years, in each format
    for y in [1970, 1971, 1972, 1994, 2000, 2023, 2024, 2069, 2100, 2400, 9999] {
        for mo in MONTHS {
            for d in 0..=32 {
                for name in NAMES {
                    for text in formats(name, y, mo, d, 8, 49, 37) {
                        cases.text(&text);
                    }
                }
            }
        }
    }
    // Every number of two digits as each of the others, and some years
    for n in 0..100 {
        for name in NAMES {
            for text in formats(name, 2000 + n, "Feb", 29, 23, 59, 59) {
                cases.text(&text);
            }
        }
        for (h, mi, s) in [(n, 0, 0), (0, n, 0), (0, 0, n)] {
            for text in formats("Sunday", 1994, "Nov", 6, h, mi, s) {
                cases.text(&text);
            }
        }
        for text in formats(NAMES[(n % 7) as usize], n * 101, "Mar", 1, 0, 0, 0) {
            cases.text(&text);
        }
    }
    // Every ASCII character, and some others, at each place of the standard's examples, in place of what is there and
    // before it
    for text in ["Sun, 06 Nov 1994 08:49:37 GMT", "Sunday, 06-Nov-94 08:49:37 GMT", "Sun Nov  6 08:49:37 1994"] {
        for i in 0..=text.len() {
            for c in (0..0x100).chain([0x2003, 0x660, 0x1f600]).map(|c| char::from_u32(c).unwrap()) {
                cases.text(&format!("{}{c}{}", &text[..i], &text[i..]));
                if i < text.len() {
                    cases.text(&format!("{}{c}{}", &text[..i], &text[i + 1..]));
                }
            }
            cases.text(&text[..i]);
            cases.text(&text[i..]);
        }
    }
    // Texts of random times, and the same with changes
    for _ in 0..200_000 {
        let end = if random.below(2) == 0 { END } else { 4_000_000_000 };
        let time = random.below(end);
        for text in texts(time) {
            cases.text(&text);
            let text = changed(&mut random, &text);
            cases.text(&text);
        }
    }
}
