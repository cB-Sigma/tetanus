# cargo-tetanus

Installs [tetanus](https://github.com/cB-Sigma/tetanus), which lets [Blood](https://blood-lang.org) programs use Rust
crates.

```sh
cargo install cargo-tetanus && cargo tetanus
```

You need Blood 0.0.25 or newer, and Clang 16 or newer. The second command builds the tool, since half of it is written in Blood,
and puts it in `~/.tetanus/bin`. It also adds a small `blood` wrapper there, which prepares Rust crates before
`blood run`. Your Blood install is not changed.

```sh
cargo tetanus --no-wrap       # without the wrapper
cargo tetanus list whatlang   # anything else goes to the tetanus command
```

To update, run the first line again. To uninstall, delete `~/.tetanus`, take its line out of your shell's startup file,
and run `cargo uninstall cargo-tetanus`.
