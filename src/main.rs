mod app;
mod ui;

use std::{
    io::{self, Stdout, stdout},
    panic,
    time::{Duration, Instant},
};

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::app::App;

/// How often the app state advances even when no input arrives.
const TICK_RATE: Duration = Duration::from_millis(200);

fn main() -> io::Result<()> {
    install_panic_hook();
    let mut terminal = init_terminal()?;
    let result = run(&mut terminal, App::new());
    restore_terminal()?;
    result
}

/// Main event loop: draw, then wait for input until the next tick is due.
fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>, mut app: App) -> io::Result<()> {
    let mut last_tick = Instant::now();

    while app.running {
        terminal.draw(|frame| ui::render(frame, &mut app))?;

        // Block on input only until the next tick is due, so animations
        // keep running while idle waiting stays cheap.
        let timeout = TICK_RATE.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            match event::read()? {
                // KeyEventKind::Press filter avoids double-handling on
                // platforms that also report key releases (e.g. Windows).
                Event::Key(key) if key.kind == KeyEventKind::Press => app.on_key(key),
                Event::Mouse(mouse) => app.on_mouse(mouse),
                // No bookkeeping needed: the next draw() call queries the
                // new terminal size and relayouts everything.
                Event::Resize(_, _) => {}
                _ => {}
            }
        }

        if last_tick.elapsed() >= TICK_RATE {
            app.on_tick();
            // Fixed-rate schedule: advance by exactly one period rather than
            // restarting from now(), so poll()'s wake-up lateness doesn't
            // accumulate (it made ticks run ~1.5% slow). If we fell a whole
            // period behind (terminal suspended, laptop asleep), resync
            // instead of firing a burst of catch-up ticks.
            last_tick += TICK_RATE;
            if last_tick.elapsed() >= TICK_RATE {
                last_tick = Instant::now();
            }
        }
    }

    Ok(())
}

fn init_terminal() -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen, EnableMouseCapture)?;
    Terminal::new(CrosstermBackend::new(stdout()))
}

/// Undo everything init_terminal() did. Safe to call more than once.
fn restore_terminal() -> io::Result<()> {
    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen, DisableMouseCapture)?;
    Ok(())
}

/// Restore the terminal before printing a panic, otherwise the message is
/// lost inside the alternate screen and the user's shell is left in raw mode.
fn install_panic_hook() {
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        let _ = restore_terminal();
        original_hook(panic_info);
    }));
}
