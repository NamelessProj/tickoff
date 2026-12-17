# Todo Slint

A small desktop to-do app written in Rust with [Slint](https://slint.dev) for the interface.

I built it to learn Slint. It's my first project with it, so it's simple and still growing, but the basics work.


## What it does

- Add a to-do with a title (required) and a description (optioonal).
- Tick a to-do on or off to mark it done.
- Scroll through your list when it gets long.


## What it doesn't do yet

- Your list isn't saved. Close the app and it's gone.
- No deleting or editing
- The top bar is a red placeholder.


## Getting started

### What you need

- **Rust 1.85 or newer.** The project uses the 2024 edition. Install it with [rustup](https://www.rust-lang.org/learn/get-started).
- **On Windows:** the Visual Studio C++ Build Tools, which rustup will point you to during install.


### Run it

```sh
git clone https://github.com/NamelessProj/todo_slint.git
cd todo_slint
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
    main.rs                 Starts the app and handles "add" and "toggle"
    todo.rs                 The Todo struct (the Rust side of the data)
ui/
    app.slint               The main window
    logic.slint             TodoItem struct + the logic global (shared state and callback)
    components/
        navbar.slint        Top bar
        add-form.slint      Title/description inputs and the add button
        todo-row.slint      One row in the list
build.rs                    Compiles the .slint files at build time
```

The UI never edits data directly. It calls `Logic.add-todo` and `Logic-toggle`,
and the Rust code in `main.rs` updates the list and pushes the change back into the Slint model.


## Editor setup

VS Code with these extensions works well: `rust-analyzer`, `CodeLLDB`, and the Slint extension `slint`.

On Windows, `.cargo/config.toml` raises the stack size. Without it, Slint debug builds can run out of stack.


## License

MIT, see [LICENSE](./LICENSE).