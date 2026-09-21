use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use ratatui::widgets::ListState;

/// Number of samples kept for the sparkline/gauge histories.
const HISTORY_LEN: usize = 120;

/// Which pane currently owns keyboard input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Metrics,
    Tasks,
}

impl Focus {
    pub fn next(self) -> Self {
        match self {
            Focus::Metrics => Focus::Tasks,
            Focus::Tasks => Focus::Metrics,
        }
    }

    // With two panes prev == next; kept separate so adding a third
    // pane only requires updating these two methods.
    pub fn prev(self) -> Self {
        self.next()
    }
}

pub struct Task {
    pub title: &'static str,
    pub done: bool,
}

/// Screen regions recorded during the last render, so mouse events can be
/// mapped back to the pane under the cursor.
#[derive(Default)]
pub struct PaneAreas {
    pub metrics: Rect,
    pub tasks: Rect,
}

pub struct App {
    pub running: bool,
    pub focus: Focus,
    pub ticks: u64,
    pub started_at: Instant,

    // Mock system metrics, advanced by a random walk each tick.
    pub cpu_percent: u16,
    pub mem_percent: u16,
    pub cpu_history: Vec<u64>,
    pub net_history: Vec<u64>,

    pub tasks: Vec<Task>,
    pub task_state: ListState,

    pub areas: PaneAreas,
    rng_state: u64,
}

impl App {
    pub fn new() -> Self {
        let tasks = vec![
            Task {
                title: "Wire up CI pipeline",
                done: true,
            },
            Task {
                title: "Add config file loading",
                done: false,
            },
            Task {
                title: "Stream real system metrics",
                done: false,
            },
            Task {
                title: "Persist task list to disk",
                done: false,
            },
            Task {
                title: "Add log viewer pane",
                done: false,
            },
            Task {
                title: "Theme support (light/dark)",
                done: false,
            },
            Task {
                title: "Publish v0.1.0 release",
                done: false,
            },
        ];

        let mut task_state = ListState::default();
        task_state.select(Some(0));

        Self {
            running: true,
            focus: Focus::Metrics,
            ticks: 0,
            started_at: Instant::now(),
            cpu_percent: 42,
            mem_percent: 61,
            cpu_history: Vec::with_capacity(HISTORY_LEN),
            net_history: Vec::with_capacity(HISTORY_LEN),
            tasks,
            task_state,
            areas: PaneAreas::default(),
            rng_state: 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        // Raw mode turns off the terminal's own Ctrl-C -> SIGINT handling, so
        // Ctrl-C arrives as an ordinary key event and has to be honoured here.
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
        {
            self.running = false;
            return;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                self.focus = self.focus.next();
            }
            KeyCode::BackTab | KeyCode::Left | KeyCode::Char('h') => {
                self.focus = self.focus.prev();
            }
            KeyCode::Down | KeyCode::Char('j') if self.focus == Focus::Tasks => {
                self.select_next_task();
            }
            KeyCode::Up | KeyCode::Char('k') if self.focus == Focus::Tasks => {
                self.select_prev_task();
            }
            KeyCode::Char(' ') | KeyCode::Enter if self.focus == Focus::Tasks => {
                self.toggle_selected_task();
            }
            _ => {}
        }
    }

    pub fn on_mouse(&mut self, mouse: MouseEvent) {
        let pos = Position::new(mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if self.areas.tasks.contains(pos) {
                    self.focus = Focus::Tasks;
                } else if self.areas.metrics.contains(pos) {
                    self.focus = Focus::Metrics;
                }
            }
            MouseEventKind::ScrollDown if self.areas.tasks.contains(pos) => {
                self.focus = Focus::Tasks;
                self.select_next_task();
            }
            MouseEventKind::ScrollUp if self.areas.tasks.contains(pos) => {
                self.focus = Focus::Tasks;
                self.select_prev_task();
            }
            _ => {}
        }
    }

    /// Wall-clock time since start. Measured, not derived from `ticks`:
    /// tick timing depends on how promptly the event loop wakes up.
    pub fn uptime(&self) -> Duration {
        self.started_at.elapsed()
    }

    /// Advance the mock metrics one step (called every TICK_RATE).
    pub fn on_tick(&mut self) {
        self.ticks += 1;

        let cpu_step = self.next_rand(13) as i32 - 6;
        self.cpu_percent = (self.cpu_percent as i32 + cpu_step).clamp(3, 97) as u16;
        push_capped(&mut self.cpu_history, self.cpu_percent as u64);

        let mem_step = self.next_rand(5) as i32 - 2;
        self.mem_percent = (self.mem_percent as i32 + mem_step).clamp(20, 95) as u16;

        // Bursty traffic: mostly low, occasional spikes.
        let net = if self.next_rand(10) < 2 {
            40 + self.next_rand(60)
        } else {
            self.next_rand(25)
        };
        push_capped(&mut self.net_history, net);
    }

    fn select_next_task(&mut self) {
        let i = match self.task_state.selected() {
            Some(i) => (i + 1) % self.tasks.len(),
            None => 0,
        };
        self.task_state.select(Some(i));
    }

    fn select_prev_task(&mut self) {
        let i = match self.task_state.selected() {
            Some(i) => (i + self.tasks.len() - 1) % self.tasks.len(),
            None => 0,
        };
        self.task_state.select(Some(i));
    }

    fn toggle_selected_task(&mut self) {
        if let Some(i) = self.task_state.selected() {
            self.tasks[i].done = !self.tasks[i].done;
        }
    }

    /// xorshift64 — good enough for mock data without pulling in `rand`.
    fn next_rand(&mut self, max: u64) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x % max
    }
}

/// "42s", "3m 07s", "2h 05m 09s" — hours appear once they're non-zero.
pub fn format_uptime(uptime: Duration) -> String {
    let secs = uptime.as_secs();
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}h {m:02}m {s:02}s")
    } else if m > 0 {
        format!("{m}m {s:02}s")
    } else {
        format!("{s}s")
    }
}

fn push_capped(history: &mut Vec<u64>, value: u64) {
    history.push(value);
    if history.len() > HISTORY_LEN {
        history.remove(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn click(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
        MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }
    }

    #[test]
    fn focus_cycles_between_the_two_panes() {
        assert_eq!(Focus::Metrics.next(), Focus::Tasks);
        assert_eq!(Focus::Tasks.next(), Focus::Metrics);
        assert_eq!(Focus::Metrics.prev(), Focus::Tasks); // prev == next with two panes
        assert_eq!(Focus::Metrics.next().next(), Focus::Metrics);
    }

    #[test]
    fn tab_and_arrows_switch_focus() {
        let mut app = App::new();
        assert_eq!(app.focus, Focus::Metrics);
        app.on_key(key(KeyCode::Tab));
        assert_eq!(app.focus, Focus::Tasks);
        app.on_key(key(KeyCode::Left));
        assert_eq!(app.focus, Focus::Metrics);
        app.on_key(key(KeyCode::Char('l')));
        assert_eq!(app.focus, Focus::Tasks);
    }

    #[test]
    fn quit_keys_stop_the_app() {
        let mut app = App::new();
        assert!(app.running);
        app.on_key(key(KeyCode::Char('q')));
        assert!(!app.running);

        let mut esc = App::new();
        esc.on_key(key(KeyCode::Esc));
        assert!(!esc.running);
    }

    #[test]
    fn ctrl_c_quits_but_plain_c_does_not() {
        let mut app = App::new();
        app.on_key(key(KeyCode::Char('c')));
        assert!(app.running); // a plain 'c' is just a key

        app.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(!app.running);

        // with Caps Lock / Shift some terminals report an uppercase C
        let mut shifted = App::new();
        shifted.on_key(KeyEvent::new(
            KeyCode::Char('C'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ));
        assert!(!shifted.running);
    }

    #[test]
    fn task_navigation_only_fires_when_tasks_focused() {
        let mut app = App::new();
        // focus is Metrics: j must not move the task selection
        app.on_key(key(KeyCode::Char('j')));
        assert_eq!(app.task_state.selected(), Some(0));
        // focus Tasks, then j/k move it
        app.focus = Focus::Tasks;
        app.on_key(key(KeyCode::Char('j')));
        assert_eq!(app.task_state.selected(), Some(1));
        app.on_key(key(KeyCode::Char('k')));
        assert_eq!(app.task_state.selected(), Some(0));
    }

    #[test]
    fn task_selection_wraps_around() {
        let mut app = App::new();
        app.focus = Focus::Tasks;
        let n = app.tasks.len();
        app.on_key(key(KeyCode::Up)); // up from first wraps to last
        assert_eq!(app.task_state.selected(), Some(n - 1));
        app.on_key(key(KeyCode::Down)); // down from last wraps to first
        assert_eq!(app.task_state.selected(), Some(0));
    }

    #[test]
    fn space_and_enter_toggle_the_selected_task() {
        let mut app = App::new();
        app.focus = Focus::Tasks;
        let before = app.tasks[0].done;
        app.on_key(key(KeyCode::Char(' ')));
        assert_eq!(app.tasks[0].done, !before);
        app.on_key(key(KeyCode::Enter));
        assert_eq!(app.tasks[0].done, before);
    }

    #[test]
    fn mouse_click_focuses_the_pane_under_the_cursor() {
        let mut app = App::new();
        app.areas.metrics = Rect::new(0, 0, 10, 10);
        app.areas.tasks = Rect::new(10, 0, 10, 10);
        app.on_mouse(click(MouseEventKind::Down(MouseButton::Left), 12, 3));
        assert_eq!(app.focus, Focus::Tasks);
        app.on_mouse(click(MouseEventKind::Down(MouseButton::Left), 3, 3));
        assert_eq!(app.focus, Focus::Metrics);
    }

    #[test]
    fn scroll_over_tasks_focuses_and_moves_selection() {
        let mut app = App::new();
        app.areas.tasks = Rect::new(0, 0, 10, 10);
        app.on_mouse(click(MouseEventKind::ScrollDown, 3, 3));
        assert_eq!(app.focus, Focus::Tasks);
        assert_eq!(app.task_state.selected(), Some(1));
    }

    #[test]
    fn tick_clamps_metrics_and_caps_history() {
        let mut app = App::new();
        for _ in 0..1000 {
            app.on_tick();
            assert!((3..=97).contains(&app.cpu_percent), "cpu out of range");
            assert!((20..=95).contains(&app.mem_percent), "mem out of range");
        }
        assert_eq!(app.ticks, 1000);
        assert!(app.cpu_history.len() <= HISTORY_LEN);
        assert!(app.net_history.len() <= HISTORY_LEN);
    }

    #[test]
    fn uptime_formats_seconds_minutes_and_hours() {
        assert_eq!(format_uptime(Duration::from_secs(0)), "0s");
        assert_eq!(format_uptime(Duration::from_secs(59)), "59s");
        assert_eq!(format_uptime(Duration::from_secs(60)), "1m 00s");
        assert_eq!(format_uptime(Duration::from_secs(3599)), "59m 59s");
        assert_eq!(format_uptime(Duration::from_secs(3600)), "1h 00m 00s");
        assert_eq!(format_uptime(Duration::from_secs(7509)), "2h 05m 09s");
        assert_eq!(format_uptime(Duration::from_millis(1999)), "1s"); // truncates
    }

    #[test]
    fn uptime_is_wall_clock_not_tick_count() {
        let mut app = App::new();
        for _ in 0..50 {
            app.on_tick(); // 50 ticks "= 10 s" under the old ticks/5 formula
        }
        assert!(app.uptime() < Duration::from_secs(1));
        app.started_at -= Duration::from_secs(90);
        assert_eq!(format_uptime(app.uptime()), "1m 30s");
    }

    #[test]
    fn rng_is_deterministic_and_bounded() {
        let (mut a, mut b) = (App::new(), App::new());
        for _ in 0..50 {
            let va = a.next_rand(100);
            assert_eq!(va, b.next_rand(100)); // same seed -> same stream
            assert!(va < 100);
        }
    }
}
