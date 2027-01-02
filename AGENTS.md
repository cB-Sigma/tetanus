# Working on tetanus

tetanus lets Blood programs use Rust crates. The tool is written in Blood; the part that reads Rust source is Rust,
and the tool calls it through a bridge it generated for itself.

| File | What it does |
|---|---|
| `main.blood` | commands and options, the `blood` wrapper, doctor |
| `project.blood` | finds crate names in Blood code, installs them, runs cargo, connects the package |
| `gen.blood`, `runtime.blood` | write the Rust bridge and the Blood bindings |
| `listing.blood`, `guide.blood` | `tetanus list`, `help` and `guide` |
| `install.blood` | the installer: downloads the newest release and runs its `install.sh` |
| `helpers/*.rs` | ready-made files for trait-heavy crates; run `./embed.sh` after editing |
| `rust/scanner.rs`, `rust/scanner/` | what can cross, worked out from Rust source with `syn` |
| `rust/gen/` | the tool's own bridge. Generated, but committed, since building the tool needs it |

How a build goes: `mentions` finds names → `cargo add` → `scanner.scan` reads the crates' source into an `Api` (types
and functions) → `rust_source` and `blood_source` write both sides from it → rustc compiles the bridge. Each function is
in its own `//@ fN` region; if rustc refuses one, it is dropped, listed with rustc's reason, and the build goes on. So
the scanner may be optimistic: rustc has the last word.

## Checks
    ./install.sh --no-wrap                  # build
    blood test                              # unit tests
    ./embed.sh --check
    cd tests/helpers && tetanus build && blood test
    cd tests/crates && tetanus build && blood test

    cargo-tetanus/bundle.sh                 # after any change to the tool: repacks it for crates.io
    cargo-tetanus/try.sh                    # installs from that package and uses it

To release: set the same version in `cargo-tetanus/Cargo.toml` (and its `Cargo.lock`), `main.blood` and `package.blood`,
run `cargo-tetanus/bundle.sh`, push, then run the Release workflow. The Homebrew tap (cB-Sigma/homebrew-tap)
picks up the release by itself within 12 hours, and builds it with the Blood version in `.github/actions/blood/action.yml`.

After changing `rust/scanner*` or the generators, run `tetanus build` here twice (the first run still uses the old
tool) and commit `rust/gen`. If a bad generator breaks that, `git checkout rust/gen` brings back a working one.

Rules: never write code that installs a crate the user did not name in `provide` or `needs`. Generated Rust may use
`unsafe` only for the pointers in `runtime.blood` and `rust_func`.
