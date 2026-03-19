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

### Prerequisites

- [Rust](https://www.rust-lang.org/) (latest stable)
- `make` (optional, for using the Makefile)
- [Trunk](https://trunkrs.dev/) (for Web/WASM builds)

### Native Desktop

To run the application natively:
```shell
make run
```

To build a release binary:
```shell
make build-release-native
# The binary will be located in the target/release directory.
```

### Web (WASM)

To run a local development server for the web version:
```shell
make web
# View it at: http://localhost:50051/index.html#dev
```

To build the optimized WASM package:
```shell
make build-release-wasm
# The output files will be in ./src/crates/autopong/dist/
```
