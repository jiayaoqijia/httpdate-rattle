<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">httpdate-rattle</h1>

<p align="center">
  <strong>The dates of HTTP, read and written, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/pyfisch/httpdate"><code>httpdate</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20httpdate%201.0.4-4%2C903%2C230%20cases-blue" alt="tested against httpdate 1.0.4: 4,903,230 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/pyfisch/httpdate"><img src="https://img.shields.io/badge/port%20of-httpdate-dea584?logo=rust&amp;logoColor=white" alt="port of: httpdate" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#which-texts-are-dates">Which texts are dates</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Header fields such as `Date`, `Last-Modified` and `Expires` hold a time as a text. Caches and servers compare these
times to decide whether an old answer is still good. A program that reads one has to know three formats, the calendar
and which day of the week a date is, and each is easy to get slightly wrong. Here it is proved for every text which time
it stands for, if any, and that each time is written as its own date.

```rust
use httpdate::{fmt_http_date, parse_http_date};
use std::time::{Duration, UNIX_EPOCH};

// The example of RFC 9110, in its three formats
let time = UNIX_EPOCH + Duration::from_secs(784_111_777);
for text in ["Sun, 06 Nov 1994 08:49:37 GMT", "Sunday, 06-Nov-94 08:49:37 GMT", "Sun Nov  6 08:49:37 1994"] {
    match parse_http_date(text) {
        Ok(read) => assert!(read == time),
        Err(error) => panic!("{}", error),
    }
    println!("{:30} = {}", text, fmt_http_date(time));
}

// It was a Sunday, and 30 February is no day.
for text in ["Mon, 06 Nov 1994 08:49:37 GMT", "Wed, 30 Feb 2000 00:00:00 GMT"] {
    match parse_http_date(text) {
        Ok(_) => panic!("read {}", text),
        Err(error) => println!("{:30}: {}", text, error),
    }
}
```

```
Sun, 06 Nov 1994 08:49:37 GMT  = Sun, 06 Nov 1994 08:49:37 GMT
Sunday, 06-Nov-94 08:49:37 GMT = Sun, 06 Nov 1994 08:49:37 GMT
Sun Nov  6 08:49:37 1994       = Sun, 06 Nov 1994 08:49:37 GMT
Mon, 06 Nov 1994 08:49:37 GMT : string contains no or an invalid date
Wed, 30 Feb 2000 00:00:00 GMT : string contains no or an invalid date
```

| Claim | Basis |
|:--|:--|
| A text is read as a time exactly if it stands for that time: a real date with its own weekday, in one of the three formats | **Proved** |
| What is written is an IMF-fixdate, and reads back as the same second | **Proved** |
| The calendar is the Gregorian one, given by its rule for leap years and the lengths of the months | **Proved** |
| It gives the same results as the Rust crate, in 4,903,230 cases | **Tested** |
| It is 1.2 to 3.4 times as fast as the Rust crate | **Measured**, on one machine |

**Related work.** Others have written dates in Rattle too:

- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/0097a5113dbc2c356eeaa918ed7ba60c3dcb8ddd/civil_time)
  has the calendar and the format of RFC 3339. Its contracts give ranges of the results.
- [johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs/tree/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/datetime)
  ports the Rust crate Jiff, which can also write an IMF-fixdate. That part has no contracts.
- [mikolalysenko/ratgnix](https://github.com/mikolalysenko/ratgnix/blob/174e10f0c1b44198c7ccabfff7a44dff4fb0f53b/crates/http/src/emit.rt),
  a web server, writes an IMF-fixdate. Its contract doesn't say which one.
- [Constantine3/rjaq](https://github.com/Constantine3/rjaq/blob/625456f64a9c21d88c44d74ad63c14d5e5686536/src/builtins/calendar.rt)
  has the calendar for jq. Contracts state parts of it.

This one adds the interface of the Rust crate, a reader for all three formats, and contracts that give the exact result
of every function, from a definition of the calendar and of the texts.

## Features

- **Reads all three formats** of [RFC 9110, section 5.6.7](https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7), and
  writes the preferred one.
- **Proved from the calendar's own rules**, for every second from 1970 to the end of 9999.
- **Only real dates.** 30 February, 25 o'clock and a wrong weekday are errors, and it is proved that they are.
- **Proved laws for callers**: a text has one time, a time has one text, and what is written reads back.
- **The time is Rattle's own `SystemTime`**, so it works with the clock and with the times of files.
- **All of the Rust crate's interface**, and no `unsafe`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/httpdate-rattle.git
cd httpdate-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/httpdate.bin)
bazel run //tests/vector_test -- $PWD/tests/vectors/httpdate.bin
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more. The test cases are a file of 163 MiB.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "httpdate_rattle")
local_path_override(module_name = "httpdate_rattle", path = "../httpdate-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@httpdate_rattle//httpdate",
    ],
)
```

## Which texts are dates

This library takes the same texts as the Rust crate does. In a few places that isn't what RFC 9110 has:

| Text | RFC 9110 | The crate and this port |
|:--|:--|:--|
| `Mon, 06 Nov 1994 08:49:37 GMT`, which was a Sunday | not valid | an error |
| `Wed, 30 Feb 2000 00:00:00 GMT` | not valid | an error |
| `sun, 06 nov 1994 08:49:37 gmt` | not valid, as case matters | an error |
| `Sat, 31 Dec 2016 23:59:60 GMT`, a leap second | valid | an error |
| `Wed, 31 Dec 1969 23:59:59 GMT`, and all before | valid | an error |
| `Sun Nov 06 08:49:37 1994` | valid, like two spaces and `6` | the time |
| spaces, tabs and line ends around a date | not part of a date | the time, without them |
| `Tuesday, 31-Dec-69 23:59:59 GMT` | depends on the year in which it is read | always 2069 |

**Years of two digits.** A date in the format of RFC 850 has only the last two digits of its year. RFC 9110 says that a
date which seems to be more than 50 years ahead is one of the past. That rule needs to know today's date. The crate has
a fixed rule instead: 70 to 99 are in the twentieth century, and 00 to 69 in the twenty-first. In 2026 the two part only
on 70 to 76, which aren't more than 50 years ahead as 2070 to 2076, while the crate takes them for 1970 to 1976. They
part on more years as time goes on, and from 2070 on the crate can't read the present in this format. A sender has to
use the preferred format anyway, and `fmt_http_date` does.

**The weekday has to be right.** RFC 9110 refers to [RFC 5322, section
3.3](https://www.rfc-editor.org/rfc/rfc5322#section-3.3) for what a weekday means, and that has the same rule. For a
year of two digits the weekday doesn't help to find the century: `Wednesday, 31-Dec-69` is an error, though that was a
Wednesday in 1969.

**Panics.** `fmt_http_date` and `HttpDate::from` panic if the time is before 1970 or after 9999. The documentation of
the Rust crate doesn't mention this. If the time comes from outside, for example from a file, check it before. The
contracts say that there is no other panic.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in two parts. The first is the calendar, in
[`httpdate/specs/Calendar.antt`](httpdate/specs/Calendar.antt):

```
is_leap year = eqb (year % 4) 0 && (not (eqb (year % 100) 0) || eqb (year % 400) 0)

month_lengths leap = [ 31, cond leap 29 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 ]

days_in_years zero = 0
days_in_years (suc years) = days_in_years years + sum (month_lengths (is_leap (1970 + years)))

days_before at =
    days_in_years (at.year - 1970)
    + sum (take (at.month - 1) (month_lengths (is_leap at.year)))
    + (at.day - 1)

seconds at = days_before at * 86400 + at.hour * 3600 + at.minute * 60 + at.second

weekday at = (days_before at + 3) % 7
```

So it adds up the years and months one by one, and 0 is a Monday. `IsReal at` says that the month has that day and that
the day has that time. The second part, [`httpdate/specs/Texts.antt`](httpdate/specs/Texts.antt), has the formats:

```
imf_fixdate at =
    take 3 (day_name (weekday at)) ++ ascii ", "
    ++ two_digits at.day ++ ascii " " ++ month_name at.month ++ ascii " " ++ four_digits at.year ++ ascii " "
    ++ clock at ++ ascii " GMT"
```

`rfc850` and `asctime` are like it. `IsHttpDate text time` says that the text is one of them for a real date that is
`time` seconds after the start of 1970, with at most white space around it.

```mermaid
flowchart LR
    src["<b>httpdate/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>httpdate/specs</b><br/>the calendar and the texts"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>httpdate/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

In contracts an `HttpDate` is the number of its seconds since 1970, and `unix d` are those of a `SystemTime`, without
the part of a second.

| Function | Promise |
|:--|:--|
| `parse_http_date` | It gives a time exactly if the text stands for it, and an error exactly if the text stands for none |
| `fmt_http_date` | It returns the IMF-fixdate of `unix d` if `d` is from 1970 to the end of 9999. Otherwise it doesn't return, but panics |
| `str::parse::<HttpDate>` | The same as `parse_http_date` |
| `HttpDate::from` | It gives `unix d`, and panics as `fmt_http_date` does |
| `SystemTime::from` | It gives the start of that second |
| `Display` | It writes the IMF-fixdate |
| `==`, `<`, `cmp` and the like | They compare the seconds |
| `Error` | Its text is that of the Rust crate's. `io::Error::from` gives an error that is neither `NotFound` nor `Interrupted` |

Nothing else here panics, and each call ends. `Debug` and the value of a hash have no contract. The kind of the
`io::Error` is `Other`, as in the Rust crate, but that is only tested: Rattle's contracts tell no other kinds apart.

[`httpdate/specs/Laws.antt`](httpdate/specs/Laws.antt) has laws for callers:

| Law | Says |
|:--|:--|
| `reads_back`, `reads_back_only` | What is written stands for the time that it was written from, and for no other |
| `one_time` | A text stands for at most one time, in whichever format |
| `one_text`, `has_text` | Each second up to the end of 9999 has exactly one IMF-fixdate |
| `one_date`, `every_time` | Each second from 1970 to the end of 9999 is that of exactly one real date |
| `in_range`, `known`, `end_is` | A date and a text are never of a later time, and the year 10000 starts just there |

[`httpdate/specs/Examples.antt`](httpdate/specs/Examples.antt) has dates that the proof checker computes from the
definition, among them the example of RFC 9110 in its three formats.

This is from [`example`](example). A server may leave out a file that the client has already. The proof is that a client
which sends back the date that it got is always told so, though the date has no parts of a second and the time of a file
does:

```rust
fn is_unchanged_after(last_modified: SystemTime) -> bool
    ensures { result ≡ true }
    total_if { ¬ (specs.IsOutside last_modified) }
    panics_only_if { specs.IsOutside last_modified }
{
    let field = fmt_http_date(last_modified);
    is_unchanged(HttpDate::from(last_modified), &field)
}
```

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones of the public functions in
  [`httpdate/src/lib.rt`](httpdate/src/lib.rt), and the definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 375 | 276 | 1,529 |

That is about four lines of proof for each line of code. Most of them tie the fast calculation of a date to the calendar
that adds up years and months, and take texts apart to show that no other date has the same one.

## Design

**Reading.** The length tells the format, since the white space is gone by then: 29 characters are an IMF-fixdate, 24
are one of `asctime`, and 30 to 33 are one of RFC 850, whose weekday is written out.

```mermaid
flowchart LR
    text["text"] --> trim["without the<br/>white space"]
    trim --> len{"its<br/>length"}
    len -- "29" --> imf["IMF-fixdate"]
    len -- "24" --> asc["asctime"]
    len -- "30 to 33" --> rfc["RFC 850"]
    len -- "other" --> no["no date"]
    imf --> parts["seven numbers"]
    asc --> parts
    rfc --> parts
    parts --> real{"a real date with<br/>this weekday?"}
    real -- "yes" --> time["seconds since 1970"]
    real -- "no" --> no
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class imf,asc,rfc,parts step
    class time good
    class no bad
```

**Names.** The three letters of a name are one number. A multiplication and a shift turn it into the place in a table of
16 rows, and one comparison shows whether the name is the one in that row. So there is no search through the names.

**From seconds to a date.** A count of days becomes a year, a month and a day with a few multiplications and divisions
by constants, without a loop. The years are counted from March, so that a leap day is the last day of its year. This is
the method of Cassio Neri and Lorenz Schneider in [*Euclidean affine functions and their application to calendar
algorithms*](https://doi.org/10.1002/spe.3172).

**An `HttpDate` is a number.** The Rust crate's type has seven fields, and writing it out is quick because the calendar
was computed before. This one has only the seconds, so comparing is one comparison, and the calendar is computed when
the date is written.

## API

| Part | Available |
|:--|:--|
| Functions | `parse_http_date`, `fmt_http_date` |
| `HttpDate` | `From<SystemTime>`, `Into<SystemTime>`, `FromStr`, `Display`, `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` |
| `Error` | `Display`, `Debug`, `std::error::Error`, `Into<io::Error>` |

### What is missing

Nothing of the Rust crate's interface. Two details differ: the value of a hash, and the size of an `HttpDate`, which has
8 bytes here as there but holds the seconds and not the parts of the date.

## Use it with an AI model

[`skills/httpdate-rattle`](skills/httpdate-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises, and
how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/httpdate-rattle
/plugin install httpdate-rattle@httpdate-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/httpdate-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that says whether an answer with this `Expires` field is still fresh at a given time, and prove it.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`httpdate/src`](httpdate/src) | The code, with its contracts |
| [`httpdate/specs`](httpdate/specs) | The definition, laws for callers, and known dates |
| [`httpdate/proofs`](httpdate/proofs) | The proofs |
| [`example`](example) | A small program with contracts of its own, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 4,903,230 cases, and compares each with what the Rust crate 1.0.4 did. They are:

- every day from 1970 to the end of 9999, each at another second, written and read back
- 200,022 times with parts of a second, also with what `Debug` prints and how each compares with the one before
- every day number from 0 to 32 of each month in 11 years, with each of the seven weekdays and in each format
- every number of two digits as a year, an hour, a minute and a second, and 100 years from 0 to 9999
- the three examples of RFC 9110 with each of 259 characters at each place, put in or in place of what is there, and cut
  off at each place
- 800,000 texts of random times, and the same with one or two changes and with white space and other characters around

Each text goes through both `parse_http_date` and `str::parse`. Each time goes through `fmt_http_date` and `Display`.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- the calendar: every fourth year is a leap year, no century is one, one too many before 1970, March of a leap year
  starts a day early, April has 31 days
- which dates are real: `24:00:00` and `:60` are times, any weekday is right, 1 January 1970 was a Friday, the year
  10000 for a year that isn't digits
- from seconds to a date: the count of days starts a day off, January and February are two years later, a constant is
  one too high, a rounding is missing, the minutes are those of the day
- names: Tuesday and Wednesday aren't found, the name of a month isn't compared, June and July are swapped, Wednesday is
  misspelt
- writing: a day below 10 has a space, hours and minutes are swapped, `UTC` for `GMT`
- reading: all is cut before white space at the end, byte 14 is white space, an asctime date or an IMF-fixdate is read
  with the white space around it, the digits of the day are swapped, the year 70 is 1870, a short year that isn't digits
  is the start of 1970, the long name is that of another weekday, a day after a space is ten days later, a colon is a
  digit, the last two digits of a year may be letters
- the interface: a part of a second counts as a whole one, the first second of 10000 is written, 9999 is refused, no
  date is the start of 1970, seconds are taken for milliseconds, an `HttpDate` loses its seconds, the error is of the
  kind `NotFound`

Each refusal counts only if the build showed a goal of a contract that stays open, or a step of a proof that fails for
values that it printed. Some proofs name the steps of the code, so a change that does no harm can be refused too, only
because a name is gone or a step has another shape. Seven such harmless changes were built as a check, such as `48` for
`b'0'` and an unused place of a table. Six built. The seventh, `*first | 0` for `*first`, was refused, as the proof
doesn't see that it is the same byte. The bug planted there first was therefore moved.

An earlier run also planted the kind `InvalidData` in place of `Other` for the error, and the build accepted it.
Rattle's contract of `io::Error` tells only `NotFound` and `Interrupted` from the other kinds, so no contract here can
say `Other`. The tests check it instead.

</details>

## Benchmarks

Nanoseconds for each call, and the lower the better. `one` is the same date each time, and `random` are 1,024 dates from
1970 to 2069, so that the processor can't foresee them. `write!` writes an `HttpDate` into a buffer, and `fmt_http_date`
makes a new `String`. `Rust` is `httpdate` 1.0.4, compiled by rustc 1.97 with LTO. Rattle always assumes a processor
with AVX2, and the last column lets rustc assume it too.

| Call | Dates | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `parse_http_date`, IMF-fixdate | one | **31** | 79 | 78 |
| | random | **32** | 109 | 112 |
| `parse_http_date`, RFC 850 | one | **36** | 77 | 77 |
| | random | **47** | 110 | 108 |
| `parse_http_date`, asctime | one | **32** | 77 | 78 |
| | random | **31** | 107 | 112 |
| `fmt_http_date` | one | **41** | 96 | 89 |
| | random | **40** | 112 | 117 |
| `write!` | one | **50** | 58 | 59 |
| | random | **50** | 76 | 76 |

These are the best of 1,600 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Who uses the Rust crate?

`hyper` does, for the `Date` field of its answers, and through it many web servers and clients in Rust.

### Why is a wrong weekday an error?

Because the Rust crate has it so, and the standard calls such a date not valid. A field with a date that isn't valid is
mostly treated as if it weren't there, which is the safe way for a cache.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `httpdate` there.

### What about leap seconds?

Unix time has none, and neither has `SystemTime`. Each day has 86,400 seconds here, and a text with `:60` is an error.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src/lib.rt`, and `Calendar.antt`, `Texts.antt` and `Times.antt` in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //httpdate:httpdate.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/httpdate-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

httpdate-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`httpdate`](https://github.com/pyfisch/httpdate), copyright (c) 2016 Pyfisch, which is under the
MIT or Apache-2.0 license, as you choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says
what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
