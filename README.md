# Tutorust

An interactive Rust learning desktop app built with Rust, `eframe`, and `egui`.

## Learning path

The course starts with 24 short absolute-beginner lessons before moving into the original core Rust, egui, and crate lessons. New concepts are introduced gradually, with plain-English definitions, small examples, hints, starter code, and tests.

## Requirements

- Stable Rust toolchain, installed with [rustup](https://rustup.rs)
- Cargo

## Build and run

```powershell
cargo run
```

Build an optimized release executable:

```powershell
cargo build --release
```

The executable will be created under `target/release/`.

## Notes

- Lesson progress is saved in `.rustcourse` in your home directory.
- The standard-library lessons run locally with `rustc`.
- egui and external-crate lessons use Cargo and may need internet access the first time so dependencies can be downloaded.
