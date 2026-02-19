# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust CLI tool that converts Western (Gregorian) dates to Chinese lunar calendar dates. It provides a command-line interface to display the lunar date, including the lunar month/day, Gan-Zhi (stem-branch) year, and Zodiac animal.

## Common Commands

```bash
# Build the project
cargo build

# Run the CLI (displays today's lunar date by default)
cargo run

# Run with specific date
cargo run -- --year 2026 --month 2 --day 19
cargo run -- -y 2026 -m 2 -d 19

# Run tests
cargo test

# Lint with clippy
cargo clippy

# Format code
cargo fmt

# Check compilation
cargo check
```

## Architecture

The project has three main modules:

- **`src/main.rs`** - CLI entry point using `clap` for argument parsing. Accepts optional `--year`, `--month`, `--day` arguments. Defaults to today's date if none provided.

- **`src/lunar.rs`** - Core lunar calendar conversion algorithm:
  - `LunarDate` struct holds lunar year, month, leap flag, and day
  - `from_western_date()` converts Gregorian to lunar date
  - `format()` outputs formatted Chinese string (e.g., "正月初三 干支丙辰 蛇年")
  - Helper functions decode month codes and calculate days between dates

- **`src/constants.rs`** - Static data arrays:
  - `CHINESE_NEW_YEAR_DATE` - Lunar New Year dates for 1900-2100
  - `CHINESE_CALENDAR_MONTH_PER_YEAR` - Month size codes (big/small months, leap month)
  - Character constants: `NUM_IN_HANZI`, `MONTHS_IN_HANZI`, `CHINESE_ZODIACS`, `CELESTIAL_STEMS`, `TERRESTRIAL_BRANCHES`

## Data Source

The algorithm uses lunar calendar data derived from the Python `zhDateTime` library (in `/reference/zhDateTime/`), which references Hong Kong Observatory's Gregorian-Lunar conversion tables for years 1901-2100.
