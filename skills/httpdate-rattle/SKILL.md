---
name: httpdate-rattle
description: "Use httpdate-rattle, which reads and writes the dates of HTTP header fields in Rattle, with proofs. Use when Rattle code (.rt files) handles Date, Last-Modified, Expires, If-Modified-Since, Retry-After or cookie dates, when porting Rust code that uses the `httpdate` crate, or when a proof needs the Gregorian calendar or a time from its text."
license: GPL-3.0-only
---

# httpdate-rattle

It turns a `SystemTime` into a text such as `Sun, 06 Nov 1994 08:49:37 GMT`, and reads that and the two older formats of
RFC 9110 back. Its contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `httpdate-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/httpdate-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "httpdate_rattle")
   local_path_override(module_name = "httpdate_rattle", path = "../httpdate-rattle")
   ```

3. Add `"@httpdate_rattle//httpdate"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with two contracts and their proofs. Copy from it, since every build of
the library checks it.

## Call it

```rattle
use httpdate::{HttpDate, fmt_http_date, parse_http_date};
use std::time::SystemTime;

let field = fmt_http_date(SystemTime::now());          // String
match parse_http_date(&field) {                        // Result<SystemTime, httpdate::Error>
    Ok(time) => ..,
    Err(_) => ..,                                      // mostly: go on as if the field weren't there
}
let date = HttpDate::from(time);                       // compares and prints, 8 bytes
```

- **`fmt_http_date` and `HttpDate::from` panic for a time before 1970 or after 9999.** The current time is fine. Check a
  time that comes from a file or a message before.
- **Parts of a second are dropped.** Compare two times as `HttpDate`s if one of them went through a text. A file's time
  is otherwise almost always a little later than its own `Last-Modified`.
- **Reading is strict**: a wrong weekday, 30 February, `:60`, a year before 1970 and other cases of the letters are
  errors. White space around the date is fine.
- **A year of two digits is from 1970 to 2069**, whatever today's date is.
- **`Retry-After` can also be a number of seconds.** Try that first, since this library reads only dates.

## Prove with it

`Rattle.httpdate.specs` has the definitions. In contracts an `HttpDate` is a number, its seconds since 1970:

| Word | Meaning |
|:--|:--|
| `IsHttpDate text time` | The text stands for that many seconds after the start of 1970 |
| `IsImfFixdate text time` | The text is the preferred format of that time |
| `unix t` | The whole seconds of a `SystemTime` since 1970 |
| `IsOutside t` | The `SystemTime` is before 1970 or after 9999 |
| `Moment`, `IsReal at`, `seconds at`, `weekday at` | A date, whether it exists, its seconds since 1970, and its weekday from 0 for Monday |
| `Reads text result`, `ReadsTime text result` | `Ok` with a time that the text stands for, or `Err` if it stands for none |

What the calls say. `.dev` prints the names of the facts, which can be a little different if a function has two such
calls:

| After | The fact is |
|:--|:--|
| `parse_http_date(s)` | `known.parse_http_date.ensures.value : ReadsTime s.now result` |
| `s.parse::<HttpDate>()` | `known.parse.ensures.value : Reads s.now result` |
| `fmt_http_date(t)` | `known.fmt_http_date.ensures.value : IsImfFixdate result (unix t)`, and `.ensures.returns_only_if : ¬ (IsOutside t)` |
| `HttpDate::from(t)` | `known.from.ensures.value : (result ≡ unix t) × ¬ (IsOutside t)` |

If your function calls one of the last two, it needs `panics_only_if { specs.IsOutside t }`, or a `requires` that rules
such a time out. With `total_if { ¬ (specs.IsOutside t) }` it also promises to end otherwise.

`Rattle.httpdate.specs.Laws` has the laws that callers need:

| Law | Says |
|:--|:--|
| `reads_back text time` | `IsImfFixdate text time → IsHttpDate text time` |
| `reads_back_only text time other` | If such a text is read as `other`, then `other ≡ time` |
| `one_time text a b` | A text stands for at most one time. Use it to show that a text stands for no later or earlier one |
| `one_text a b time` | Two IMF-fixdates of one time are the same text |
| `has_text time small` | Each time below `end` has one |
| `known text time` | `IsHttpDate text time → time < end` |
| `every_time`, `one_date`, `in_range` | Times below `end` and real dates match one to one |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses `one_time` and `reads_back`. To use a fact about the
result of a `match`, take `subst (Reads text) way.in-Ok.is known.parse.ensures.value`, and the same with `in-Err`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
