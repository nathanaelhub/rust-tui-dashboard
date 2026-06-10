use crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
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
            Task { title: "Wire up CI pipeline", done: true },
            Task { title: "Add config file loading", done: false },
            Task { title: "Stream real system metrics", done: false },
            Task { title: "Persist task list to disk", done: false },
            Task { title: "Add log viewer pane", done: false },
            Task { title: "Theme support (light/dark)", done: false },
            Task { title: "Publish v0.1.0 release", done: false },
        ];

        let mut task_state = ListState::default();
        task_state.select(Some(0));

        Self {
            running: true,
            focus: Focus::Metrics,
            ticks: 0,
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

fn push_capped(history: &mut Vec<u64>, value: u64) {
    history.push(value);
    if history.len() > HISTORY_LEN {
        history.remove(0);
    }
}
