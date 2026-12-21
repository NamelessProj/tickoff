# Tickoff

A small desktop to-do app written in Rust, with [Slint](https://slint.dev) for the interface.

I built it to learn Slint. It's my first project with it, so it's simple and still growing, but the basics work.


## What it does

- Create projects, each with a name (required) and a description (optional).
- Pick a project from the list on the left to open it. A new project opens right away.
- Add to-dos to the selected project with a title (required) and a description (optional).
- Tick a to-do on or off to mark it done.
- Each project only shows its own to-dos.
- Long names get cut off with "..." so the list stays tidy.
- Everything is saved to disk, so your projects and to-dos are still there next time. On launch the app opens the first project.
- With no projects yet, the app opens straight on the "new project" page.


## What it doesn't do yet

- No deleting or editing, for projects or to-dos.


## Where the data lives

Each project gets its own JSON file, `project-<id>.json`, holding the project and its to-dos. The files sit in a `projects` folder inside the app's data directory:

| OS | Location |
| --- | --- |
| Windows | `%APPDATA%\NamelessProj\Tickoff\data\projects` |
| macOS | `~/Library/Application Support/NamelessProj.Tickoff/projects` |
| Linux | `~/.local/share/tickoff/projects` |

The app saves after every change: adding a project, adding a to-do, or ticking one.

Saves go to a `.tmp` file first and are then renamed over the real one, so a crash mid-save can't leave half a file behind.
If a file can't be read when the app starts, it gets renamed to `project-<id>.json.broken` and skipped, and the rest still load.
Your data isn't deleted, so you can open the `.broken` file and fix it by hand.

If a save fails, the app prints the error to stderr and keeps running.


## Getting started

### What you need

- **Rust 1.85 or newer.** The project uses the 2024 edition. Install it with [rustup](https://www.rust-lang.org/learn/get-started).
- **On Windows:** the Visual Studio C++ Build Tools, which rustup will point you to during install.


### Run it

```sh
git clone https://github.com/NamelessProj/tickoff.git
cd tickoff
cargo run
```

The first build takes a while because Slint compiles from source. Later builds are much faster.

For an optimized build:
```sh
cargo build --release
```

The binary ends up in `target/release/`.


### Faster UI work

If you're tweaking `.slint` files, live preview reloads them when you save, with no rebuild:
```sh
# macOS / Linux / Git Bash
SLINT_LIVE_PREVIEW=1 cargo run --features slint/live-preview
```

```powershell
# PowerShell
$env:SLINT_LIVE_PREVIEW=1; cargo run --features slint/live-preview
```

Rebuild normally if you rename a property or callback that Rust code uses.


## How it's put together

```
src/
    main.rs         Starts the app and wires up the callbacks
    class.rs        Rust-side data (Todo, TodoProject)
    storage.rs      Loads and saves projects as JSON files
    constant.rs     App name, organization and other shared constants
    help.rs         Small helpers
ui/
    app.slint       Main window and page switching
    logic.slint     Shared structs and the Logic global (state + callback)
    components/     One file per piece of UI (project list, to-do panel, forms, row)
build.rs            Compiles the .slint files at build time
```

The UI never edits data directly. It calls `Logic.add-todo`, `Logic.add-project` and `Logic.toggle`.
The Rust code in `main.rs` updates its own list and pushes the change back into the Slint models.

Which project's to-dos you see is decided on the Slint side. Every to-do carries a `project-id`,
and the panel only shows the ones that match `Logic.current-project`.

Storage uses `serde` and `serde_json` for the files and `directories` to find the right folder on each OS.


## Continuous integration

A GitHub Actions workflow in [`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs on every push to `main` and on pull requests.
It checks formatting and clippy, then builds and tests on Linux and Windows.

Before opening a PR, you can run the same checks locally:
```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```


## Editor setup

VS Code with these extensions works well: `rust-analyzer`, `CodeLLDB`, and the Slint extension `slint`.

On Windows, `.cargo/config.toml` raises the stack size. Without it, Slint debug builds can run out of stack.


## License

MIT, see [LICENSE](./LICENSE).