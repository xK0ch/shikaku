# Shikaku

A browser game of the Japanese logic puzzle [Shikaku](https://en.wikipedia.org/wiki/Shikaku). It is written in Rust with [Leptos](https://leptos.dev) and runs as WebAssembly.
Live: [shikaku.fynn-koch.de](https://shikaku.fynn-koch.de)

## Requirements

| Tool  | Version |
| ----- | ------- |
| Rust  | 1.95+   |
| Trunk | 0.22    |

Install the WebAssembly target and Trunk once:

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
```

## Structure

```
src/
├── main.rs        App component, board sizes, generator settings per size
├── ui.rs          Board component: drawing and removing rectangles
├── game.rs        Puzzle, clue and rectangle types, placement rules
├── generator.rs   Random puzzles with a unique solution
├── solver.rs      Backtracking solver that counts solutions
└── i18n.rs        German and English texts
fonts/             Self-hosted Fraunces and JetBrains Mono with their licenses
index.html         Page shell and all CSS
nginx.conf         Static file server in the container
```

## Run locally

| Command                 | Effect                                                                |
| ----------------------- | --------------------------------------------------------------------- |
| `trunk serve`           | Starts the dev server with rebuild on change at http://localhost:8080 |
| `cargo test`            | Runs the tests                                                        |
| `trunk build --release` | Builds the static site to `dist/`                                     |

## Deployment

The site runs as an nginx container behind the [reverse-proxy](https://github.com/xK0ch/reverse-proxy). The Traefik labels in `docker-compose-shikaku.yml` route `shikaku.fynn-koch.de` to it.

1. Create the Docker network `proxy-net` once on the server: `docker network create proxy-net`.
2. Run the Jenkins pipeline. It builds the image and starts the container with `docker compose -f docker-compose-shikaku.yml up --build -d`.

The Docker build runs `cargo test` before the release build. A failing test stops the deployment.

## Decisions

**Only puzzles with exactly one solution.** The generator tiles the board with random rectangles and keeps the tiling only if the solver finds exactly one solution. If the solver exceeds its node budget, the puzzle counts as ambiguous and the generator tries again.

**Area mix instead of a few huge rectangles.** For each rectangle the generator first picks an area within the limits of the board size and favours small areas. Then it picks a shape with that area. On boards above 400 cells, each clue moves to the corner that leaves the fewest possible rectangles.

**Seeded tests.** The generator tests use a fixed seed. A random failure would otherwise stop a deployment.

**Self-hosted fonts.** Loading fonts from Google sends the IP address of every visitor to Google. If you replace a font file, give it a new name, because nginx caches font files for one year.

**Pointer events.** Mouse, touch and pen use the same pointer events, so the game works on phones and tablets.
