# Tickoff

A small desktop to-do app written in Rust, with [Slint](https://slint.dev) for the interface.

I built it to learn Slint. It's my first project with it, so it's simple and still growing, but the basics work.


## Download

Grab the latest build from the [Release page](https://github.com/NamelessProj/tickoff/releases/latest).

| File | What it is |
| --- | --- |
| `tickoff-<version>-windows-x86_64.exe` | Windows app, ready to run. Download and double-click. |
| `tickoff-<version>-windows-x86_64.zip` | The same Windows `.exe`, compressed for a smaller download. |
| `tickoff-<version>-linux-x86_64.tar.gz` | Linux binary, compressed |

The "Source code" archives the GitHub adds to each release contain the source only, not a runnable app.

**Windows:** Windows SmartScreen may warn about an unrecognized app because the `.exe` isn't signed. Choose "More info", then "Run anyway".

**Linux:**
```sh
tar -xzf tickoff-<version>-linux-x86_64.tar.gz
./tickoff
```

If you get "permission denied", run `chmod +x tickoff`. The app needs the fontconfig and xkbcommon librairies, which most desktop distros already have.

**macOS:** there is no prebuilt binary yet. [Build it from source](#getting-started).


## What it does

- Create projects, each with a name (required) and a description (optional).
- Pick a project from the list on the left to open it. A new project opens right away.
- Add to-dos to the selected project with a title (required) and a description (optional).
- Tick a to-do on or off to mark it done.
- Edit a project's or a to-do's title and description.
- Delete a project (with all its to-dos) or a single to-do.
- Each project only shows its own to-dos.
- Long names get cut off with "..." so the list stays tidy.
- Everything is saved to disk, so your projects and to-dos are still there next time. On launch the app opens the first project.
- With no projects yet, the app opens straight on the "new project" page.


## What it doesn't do yet

- Editing and deleting are implemented in the Rust code, but the interface doesn't expose them yet.


## Where the data lives

Each project gets its own JSON file, `project-<id>.json`, holding the project and its to-dos. The files sit in a `projects` folder inside the app's data directory:

| OS | Location |
| --- | --- |
| Windows | `%APPDATA%\NamelessProj\Tickoff\data\projects` |
| macOS | `~/Library/Application Support/NamelessProj.Tickoff/projects` |
| Linux | `~/.local/share/tickoff/projects` |

The app saves after every change: adding, editing or deleting a project or a to-do, or ticking one.

Deleting a project also removes its `project-<id>.json` file.

Saves go to a `.tmp` file first and are then renamed over the real one, so a crash mid-save can't leave half a file behind.
If a file can't be read when the app starts, it gets renamed to `project-<id>.json.broken` and skipped, and the rest still load.
Your data isn't deleted, so you can open the `.broken` file and fix it by hand.

If a save fails, the app prints the error to stderr and keeps running.


## Getting started

### What you need

- **Rust 1.85 or newer.** The project uses the 2024 edition. Install it with [rustup](https://www.rust-lang.org/learn/get-started).
- **On Windows:** the Visual Studio C++ Build Tools, which rustup will point you to during install.
- **On Linux:** the fontconfig and xkbcommon development packages. On Debian or Ubuntu:
    ```sh
    sudo apt-get install -y libfontconfig-dev libxkbcommon-dev
    ```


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
    handlers/       Callbacks, grouped by domain (todo, project)
    main.rs         Starts the app and loads data
    class.rs        Rust-side data (Todo, Project)
    constant.rs     App name, organization and other shared constants
    help.rs         Small helpers
    state.rs        Shared app state and the Rust <-> Slint conversions
    storage.rs      Loads and saves projects as JSON files
ui/
    components/     One file per piece of UI (project list, to-do panel, forms, row)
    app.slint       Main window and page switching
    logic.slint     Shared structs and the Logic global (state + callbacks)
build.rs            Compiles the .slint files at build time
```

The UI never edits the data directly. It calls callbacks on the `Logic` global (`add-todo`, `toggle-todo`, `edit-project`, `delete-project`, and so on).
Each callback is registered in [`src/handlers`](./src/handlers/), which updates the shared lists held in `AppState` ([`state.rs`](./src/state.rs)), saves, and pushes the change back into the Slint models.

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


## Releasing

Releases are automated by [`.github/workflows/release.yml`](.github/workflows/release.yml).

1. Bump `version` in `Cargo.toml`, run `cargo build` so `Cargo.lock` updates, and merge both to `main`.
2. Tag that commit with the same version and push the tag:
    ```sh
    git tag v1.0.1
    git push origin v1.0.1
    ```

The tag must match the version in `Cargo.toml` (`v1.0.1` for `1.0.1`), otherwise the workflow stops.
It then runs the tests on Linux and Windows, builds releaes binaries, and publishes a GiHub release with the downloads above and the auto-generated notes.


## Editor setup

VS Code with these extensions works well: `rust-analyzer`, `CodeLLDB`, and the Slint extension `slint`.

On Windows, `.cargo/config.toml` raises the stack size. Without it, Slint debug builds can run out of stack.


## License

MIT, see [LICENSE](./LICENSE).