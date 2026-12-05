---
title: clap, structopt and termion
section: app-libs
order: 60
roadmap: [clap, structopt, termion, CLI Utilities]
summary: Command-line parsing with derive, subcommands and env fallbacks; why structopt is retired; terminal colours. clap 4.6.
---

clap parses command-line arguments. With the derive API you describe the options as a struct and clap generates parsing, validation, `--help` and `--version`. **structopt** was the original derive crate; its features were merged into clap 3, and it is now in maintenance mode, so new code uses clap's derive. **termion** is a small Unix-only library for terminal colours, cursor control and raw input.

## Cheat sheet

| You want to | Write |
|---|---|
| Parse into a struct | `#[derive(Parser)] struct Cli { .. }`, then `let cli = Cli::parse();` |
| Name, version, about | `#[command(name = "shop", version, about)]` |
| A positional argument | a plain field: `name: String` |
| A flag | `#[arg(short, long)] verbose: bool` |
| An option with a default | `#[arg(long, default_value = "shop.db")] db: String` |
| Read from the environment | `#[arg(long, env = "SHOP_DB")]` (feature `env`) |
| Optional or repeated | `Option<String>`, `Vec<String>` |
| Fixed choices | an enum with `#[derive(ValueEnum)]`, `#[arg(value_enum)]` |
| Subcommands | `#[command(subcommand)] command: Command` with `#[derive(Subcommand)] enum Command` |
| Help text | doc comments `///` on fields and variants become `--help` text |
| Parse a test list | `Cli::try_parse_from(["shop", "add", "tea"])` |
| From structopt | `StructOpt` becomes `Parser`, `#[structopt(..)]` becomes `#[arg(..)]` or `#[command(..)]` |
| Terminal colours | `termion::color::Fg(color::Green)`, `termion::style::Bold`, then `Reset` |

## A CLI with subcommands

{{example clap_cli}}

## Terminal styling with termion

termion writes ANSI escape codes. The example prints them with `{:?}` so you can see them; printed normally they show as colours. For cross-platform terminals (including Windows) use `crossterm`, and for full-screen apps `ratatui`.

{{example termion_style}}

## Coming from Ruby or JavaScript

- clap's derive is like Thor or commander/yargs, with types: `--qty abc` is rejected before your code runs, with a helpful message.

## Common errors

**"error: the following required arguments were not provided".** A positional field is not optional. Make it `Option<T>` or give it a default.

**E0599, no function `parse` found.** The `derive` feature is off, or `use clap::Parser;` is missing.

**"Command shop: Argument names must be unique".** Two fields map to the same long name, often through `global = true` options or flattened structs.

## Under the hood

The derive builds a `clap::Command` description at run time and fills your struct from the parsed matches. Help output, suggestions for misspelled flags and shell completions (`clap_complete`) all come from that description.

## Links

- [clap derive tutorial](https://docs.rs/clap/4.6.10/clap/_derive/_tutorial/index.html) and [docs.rs](https://docs.rs/clap/4.6.10/clap/)
- [structopt (maintenance mode)](https://github.com/TeXitoi/structopt) and [termion](https://docs.rs/termion/4.0.6/termion/)
