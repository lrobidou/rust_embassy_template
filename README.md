# Rust template

This template provides:
- A cargo config that:
    - Uses a runner to flash your code to your RP2040 when running `cargo run`
    - Uses the thumbv6m-none-eabi target
    - Uses only one codegen unit for the release mode.
    - Uses "lto = "true"" for release mode.
    - Sets opt-level to "z" in release mode.
- A coverage script to do run test coverage.
- A rust toolchain for supporting thumbv6m-none-eabi.
- A Cargo.toml for embassy dependencies.
- A memory.x, included in your binary thanks to the build.rs.
- Firmwares (cyw43-firmware)
- A vscode/settings.json to informa your IDE about the target
- An AGPL license. If you don't like it, feel free to choose another template. 

## How to use:
Download the firmwares into cyw43-firmware before running.