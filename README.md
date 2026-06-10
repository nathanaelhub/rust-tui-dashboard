# rust-tui-dashboard

An interactive terminal dashboard built in Rust with [ratatui](https://ratatui.rs) and
[crossterm](https://github.com/crossterm-rs/crossterm).

![layout](https://img.shields.io/badge/ratatui-0.30-blue) ![crossterm](https://img.shields.io/badge/crossterm-0.29-blue)

![demo](demo.gif)

## Features

- **Three-region layout** — header (title + uptime), main canvas split into a live
  System Metrics pane (CPU/memory gauges, network sparkline) and an interactive
  Task List, and a footer showing context-sensitive key hints.
- **Tick-based event loop** — `event::poll` with a deadline derived from a 200 ms
  tick rate, so animations advance smoothly while the app sleeps when idle.
- **Focus state machine** — `Focus` enum tracks which pane owns keyboard input;
  the focused pane's border lights up and the footer hints change.
- **Mouse support** — click a pane to focus it, scroll to move the task selection.
- **Resize-safe** — layout is recomputed from the real terminal size every frame.
- **Graceful teardown** — a panic hook restores raw mode, the alternate screen, and
  mouse capture before the panic message prints, so your shell is never left broken.

## Run

```sh
cargo run
```

## Keys

| Key | Action |
| --- | --- |
| `q` / `Esc` | Quit |
| `Tab` / `←` `→` / `h` `l` | Switch focused pane |
| `↑` `↓` / `j` `k` | Move task selection (Tasks pane) |
| `Space` / `Enter` | Toggle task done (Tasks pane) |
| Mouse click / scroll | Focus pane / move selection |

## Structure

```
src/
├── main.rs   # terminal setup/teardown, panic hook, event loop
├── app.rs    # App state, focus state machine, input + tick handlers
└── ui.rs     # layout and widget rendering
```
