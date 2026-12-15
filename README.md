# apikhoj — Offline Rust CLI to Search 2,700+ Public APIs

**apikhoj** (API + *khoj*, Hindi for "search") is a small, fast, offline
Rust CLI that parses a [public-apis](https://github.com/public-apis/public-apis)
style README and lets you count, list, search, and export its API entries
as JSON — no network, no dependencies, standard library only.

## Status

- **Offline Rust CLI** — standard library only, zero dependencies, no network access.
- **Verified snapshot (2026-12-16):** parsed **2,701 API entries across 51 categories** from a public-apis-style README. That count belongs to that snapshot; the upstream list changes over time, and apikhoj reads whatever local file you point it at.
- **Tests:** 9/9 passing at that verification.
- **Licence:** MIT (see `LICENSE`).

It understands the upstream table format exactly as published:

- Categories are `###` headings.
- Each category holds a 5-column table:
  `API | Description | Auth | HTTPS | CORS`
- Header and rows work with or without a leading `|`.
- A `|` inside a description is kept; the last three cells stay
  Auth / HTTPS / CORS.
- Sponsored and MCP-server tables (different formats) are skipped.

## Install

Requires Rust 1.70 or newer (declared as `rust-version` in
`Cargo.toml`); zero dependencies, so builds work offline after the
toolchain is installed.

```sh
cargo install --git https://github.com/xvibaan/apikhoj
# or, from a local clone:
git clone https://github.com/xvibaan/apikhoj
cd apikhoj
cargo build --release   # binary: target/release/apikhoj
```

## Usage

Point it at a local copy of the upstream README:

```sh
git clone https://github.com/public-apis/public-apis
cargo run --release -- public-apis/README.md count
cargo run --release -- public-apis/README.md categories
cargo run --release -- public-apis/README.md list
cargo run --release -- public-apis/README.md search weather
cargo run --release -- public-apis/README.md json > apis.json
```

Commands:

| Command | Output |
|---|---|
| `count` | Total number of API entries |
| `categories` | Each category with its entry count |
| `list` | Every entry: `[Category] Name — Description (URL)` |
| `search TERM` | Entries whose name, description, or category match `TERM` (case-insensitive) |
| `json` | All entries as JSON: category, name, url, description, auth, https, cors |

Try it on the bundled dummy sample (invented entries, format only):

```sh
cargo run -- sample.md count        # 3
cargo run -- sample.md search rain  # [Weather] DummyRain — Rain forecast dummy
```

## Build and test

```sh
cargo test --offline
cargo build --release
```

Zero dependencies, so builds work fully offline.

## Provenance and licence

This is an original implementation written for the HOST AI project.
No upstream code or data is copied into this repository; the sample
entries are invented. The upstream
[public-apis](https://github.com/public-apis/public-apis) list is
MIT licensed (default branch `master`); if you redistribute its data,
keep its MIT notice with it. See `NOTICES.md`.

Licensed under the MIT License — see `LICENSE`.


## More open-source projects by ViBAAN

- [HostCode](https://github.com/xvibaan/hostcode) — native Rust code editor, no Electron, zero telemetry
- [HostNavik](https://github.com/xvibaan/hostnavik) — Rust headless AI browser without Chromium
- [sansgloss](https://github.com/xvibaan/sansgloss) — Rust scanner for AI-generated-looking UI
- [kerfwell](https://github.com/xvibaan/kerfwell) — design-polish skill + Rust UI checker
- [RozgarAI](https://github.com/xvibaan/rozgarai) — self-earning agent experiment, paper mode only
- [HOST AI Hinglish Model](https://github.com/xvibaan/host-ai-hinglish-model) — small offline Hinglish LLM experiment

Built in the open as part of HOST AI. Honest status over hype: if a project is staging, paper-mode, or not production-ready, its README says so.
