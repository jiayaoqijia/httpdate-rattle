# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `httpdate`

Copyright (c) 2016 Pyfisch, under the [MIT](licenses/httpdate/LICENSE-MIT) or
[Apache-2.0](licenses/httpdate/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `httpdate/src/lib.rt`, `httpdate/src/error.rt` | The interface of version 1.0.4, in its `src/lib.rs` and `src/date.rs`: the names, the signatures, what each function does, and the texts of the error and of the panics |
| `httpdate/src/read.rt`, `httpdate/src/write.rt` | Which texts it takes and writes, in its `src/date.rs`. The code is new |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The calendar

`calendar::date` in `httpdate/src/calendar.rt` uses the method and the constants of Cassio Neri and Lorenz Schneider,
*Euclidean affine functions and their application to calendar algorithms*, Software: Practice and Experience, 2022
([doi:10.1002/spe.3172](https://doi.org/10.1002/spe.3172)). The code and the proof are new.

## The formats

`httpdate/specs/Texts.antt` has the three formats of [RFC 9110, section
5.6.7](https://www.rfc-editor.org/rfc/rfc9110#section-5.6.7), by R. Fielding, M. Nottingham and J. Reschke. The comments
and `httpdate/specs/Examples.antt` have its example, 6 November 1994. It copies no other text from there.

## Dates elsewhere in Rattle

The [README](README.md) names other work. Nothing here is copied from it.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
