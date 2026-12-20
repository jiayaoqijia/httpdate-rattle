# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`parse_http_date` gives a time exactly if the text stands for it, and an error exactly if it stands for none.** The
same holds for `str::parse::<HttpDate>`. The contracts are in [`src/lib.rt`](httpdate/src/lib.rt). Which texts stand for
a time is in [`specs/Texts.antt`](httpdate/specs/Texts.antt), and when a date is, in
[`specs/Calendar.antt`](httpdate/specs/Calendar.antt).

**`fmt_http_date` and `Display` give the IMF-fixdate of the time**, without the part of a second.

**What is written reads back as the same second, and as no other.** A text has at most one time, and each second from
1970 to the end of 9999 has exactly one date and one IMF-fixdate. These laws are in
[`specs/Laws.antt`](httpdate/specs/Laws.antt).

**Only `fmt_http_date` and `HttpDate::from` can panic**, and only for a time before 1970 or after 9999. For any other
time they return, and everything else here always does.

**Two `HttpDate`s compare as their times do.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time of a call depend on the data? | Yes |
| Does it behave as the Rust crate does? | 4,903,230 cases give the same results. The contracts say nothing of the crate |
| Does it do all that RFC 9110 asks? | No. The [README](README.md#which-texts-are-dates) has the differences, which are the Rust crate's too |
| What does `Debug` print? | It has no contract. The tests compare it with the Rust crate |
| Is the error's kind `Other` as an `io::Error`? | The tests say so. The contract says only that it's neither `NotFound` nor `Interrupted` |
| Is the clock right? | Nothing. A `SystemTime` is what the system says |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** It is about 120 lines. [`specs/Examples.antt`](httpdate/specs/Examples.antt) has known dates
  that the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **The contract of `SystemTime`** in Rattle's library, which says that it counts nanoseconds and where 1970 is.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was a build from a clean clone, without a cache from earlier builds. A later build may use one.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
