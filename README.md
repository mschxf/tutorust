# RustCourse

An interactive Rust learning desktop application built with Rust, `eframe`, and `egui`.

## Requirements

- Rust toolchain (stable), installed with [rustup](https://rustup.rs)
- Cargo

## Build and run

From this directory:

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
- Some lessons use additional crates and may need an internet connection the first time they are checked.
