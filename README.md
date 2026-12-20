# cronex

[![Release](https://img.shields.io/github/v/release/XRen78/cronex?style=flat-square&color=58a6ff)](https://github.com/XRen78/cronex/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-zero--deps-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

**Zero-dependency Rust CLI** to validate cron expressions, explain them in plain English, and compute upcoming UTC run timestamps — like `crontab.guru` in your terminal.

```text
$ cronex explain "*/15 9-17 * * 1-5"
Expression: */15 9-17 * * 1-5
Runs at minute 0, 15, 30, 45, past hour 9, 10, 11, 12, 13, 14, 15, 16, 17, every day, every month, on Mon, Tue, Wed, Thu, Fri.

$ cronex next "0 9 * * 1" --count 3 --from 2026-12-14T09:00:00Z
 1. 2026-12-21 09:00 UTC (Mon)
 2. 2026-12-28 09:00 UTC (Mon)
 3. 2027-01-04 09:00 UTC (Mon)
```

## Reproducing a schedule

`next` reports runs strictly after the supplied UTC timestamp. A run that falls
exactly on `--from` is not included. Omit `--from` to start from the current time.

Use `--from YYYY-MM-DDTHH:MM:SSZ` with a four-digit year (0001–9999), uppercase
`T` and `Z`, and whole seconds. Numeric UTC offsets, fractional seconds, and
leap seconds are not accepted.

## Installation

Download from [Releases](https://github.com/XRen78/cronex/releases) or install from source:

```bash
cargo install --git https://github.com/XRen78/cronex
```

## License

MIT — see [LICENSE](./LICENSE).
