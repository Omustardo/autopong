# Autopong Screensaver

A dynamic grid of autonomous Pong games that plays itself, designed as a screensaver-style application. Built with Rust and [egui](https://github.com/emilk/egui).

See it live: [https://www.omustardo.com/share/autopong/](https://www.omustardo.com/share/autopong/)

## Features

- **Retro Classic Aesthetic**: High-contrast black background with white paddles, balls, and dashed centerlines.
- **Dynamic Grid Layout**: Automatically adjusts the number of rows and columns to fill the available window space.
- **Autonomous Play**: Each game instance runs independently with paddles that track the ball.
- **Organic Variation**: Paddles have a maximum movement speed, allowing them to eventually miss the ball and trigger a randomized reset for that specific game.
- **Cross-Platform**: Runs natively on Desktop (Linux, Windows) and in the browser via WebAssembly (WASM).

## How it Works

The application uses a tick-based physics system to update multiple Pong game instances in parallel. Each game calculates its own ball trajectory, collisions, and paddle AI. When a window is resized, the grid dynamically re-allocates space and initializes or removes game instances to fit the new dimensions.

## Build and Run

Everything goes through Bazel. Cargo files are kept so `cargo build` and
`cargo run` work for anyone who prefers them.

### Native Desktop

```shell
bazel run //:desktop
```

### Web (WASM)

```shell
bazel build //:web_dist
# A static site: index.html, autopong.js, autopong_bg.wasm, sw.js, manifest.json,
# favicon.ico and assets/. Serve the extracted tarball with any HTTP server:
mkdir -p /tmp/site && tar -xf bazel-bin/web_dist.tar -C /tmp/site
python3 -m http.server --directory /tmp/site 8000
# then open http://localhost:8000/index.html#dev   ("#dev" disables the service worker cache)
```
