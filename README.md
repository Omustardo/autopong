# egui template

A starting point for writing an application that runs natively on desktop and in the browser using WASM.

I extracted this from a larger project I've been working on since I wanted an
easier starting point when working on smaller projects. I made it a template
rather than a library so it's a starting point to modify, rather than
something to build on top of.

See it live: https://www.omustardo.com/share/autopong/

## What you get

* UI made with http://egui.rs. Support for resizeable and movable panels
* Saving and loading of state, on both desktop and web. Export and import from clipboard is also supported
* Saving and loading of UI layout
* `make run` and `make web` for locally running on desktop and wasm
* `make tidy` runs formatting and LICENSE file generation
* `make licenses-check` uses `deny.toml` to ensure that you only depend on code that is licensed in ways that you want
* Menu bar
* A tick-based update system, intended for making games
* A logging library

The code is meant to be modifiable, so any of these should be straightforward to remove if they aren't needed for your project.

## Build and Run

### Native

Run:
```shell
make run
```

Build (release):
```shell
make build-release-native

# The generated binary is:
./target/release/app
```

### Web

Run:
```shell
make web

# View it at: http://localhost:50051/index.html#dev
# "#dev" prevents caching.
```

Build:
```shell
make build-release-wasm

# The generated files are in:
./src/crates/autopong/dist/
# You can serve them locally with:
python3 -m http.server 8000 -d ./src/crates/autopong/dist/
# Or package them up and put them in a static HTTP server.
```

Building for web will output a `index.html` file, and other files to be served
alongside it. It assumes that it will be served at the root URL of your website.
If you want to use a different URL, modify the `build-release-wasm` section
of the `Makefile`. There is more detail in the comments there.

