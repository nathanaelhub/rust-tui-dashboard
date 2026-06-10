use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Gauge, List, ListItem, Paragraph, Sparkline},
};

use crate::app::{App, Focus};

const ACCENT: Color = Color::Cyan;
const DIM: Color = Color::DarkGray;

pub fn render(frame: &mut Frame, app: &mut App) {
    let [header, main, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(3),
    ])
    .areas(frame.area());

    let [metrics, tasks] =
        Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)]).areas(main);

    // Remember where the panes ended up so App can hit-test mouse events.
    app.areas.metrics = metrics;
    app.areas.tasks = tasks;

    render_header(frame, header, app);
    render_metrics(frame, metrics, app);
    render_tasks(frame, tasks, app);
    render_footer(frame, footer, app);
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let uptime_secs = app.ticks / 5; // 5 ticks per second at 200ms
    let title = Line::from(vec![
        Span::styled(" ⚡ Term Dashboard ", Style::new().fg(ACCENT).bold()),
        Span::styled(
            format!("· uptime {}m {:02}s", uptime_secs / 60, uptime_secs % 60),
            Style::new().fg(DIM),
        ),
    ]);
    let header = Paragraph::new(title)
        .block(Block::bordered().border_style(Style::new().fg(DIM)))
        .alignment(Alignment::Left);
    frame.render_widget(header, area);
}

fn render_metrics(frame: &mut Frame, area: Rect, app: &App) {
    let block = pane_block(" System Metrics ", app.focus == Focus::Metrics);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [cpu_area, mem_area, sparklines] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Min(0),
    ])
    .areas(inner);
    let [cpu_hist_area, net_area] =
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(sparklines);

    let cpu = Gauge::default()
        .block(Block::new().title(Line::from("CPU".bold())))
        .gauge_style(Style::new().fg(ACCENT).bg(Color::Black))
        .percent(app.cpu_percent.min(100));
    frame.render_widget(cpu, cpu_area);

    let mem = Gauge::default()
        .block(Block::new().title(Line::from("Memory".bold())))
        .gauge_style(Style::new().fg(Color::Magenta).bg(Color::Black))
        .percent(app.mem_percent.min(100));
    frame.render_widget(mem, mem_area);

    let cpu_hist = Sparkline::default()
        .block(Block::new().title(Line::from("CPU History".bold())))
        .style(Style::new().fg(ACCENT))
        .data(window(&app.cpu_history, cpu_hist_area.width));
    frame.render_widget(cpu_hist, cpu_hist_area);

    let net = Sparkline::default()
        .block(Block::new().title(Line::from("Network I/O".bold())))
        .style(Style::new().fg(Color::Green))
        .data(window(&app.net_history, net_area.width));
    frame.render_widget(net, net_area);
}

/// Last `width` samples, oldest first, so the newest value sits at the
/// right edge of the sparkline.
fn window(history: &[u64], width: u16) -> impl Iterator<Item = u64> + '_ {
    let start = history.len().saturating_sub(width as usize);
    history[start..].iter().copied()
}

fn render_tasks(frame: &mut Frame, area: Rect, app: &mut App) {
    let focused = app.focus == Focus::Tasks;
    let items: Vec<ListItem> = app
        .tasks
        .iter()
        .map(|task| {
            let (marker, style) = if task.done {
                ("[x] ", Style::new().fg(DIM).add_modifier(Modifier::CROSSED_OUT))
            } else {
                ("[ ] ", Style::new())
            };
            ListItem::new(Line::from(vec![
                Span::styled(marker, Style::new().fg(ACCENT)),
                Span::styled(task.title, style),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(pane_block(" Tasks ", focused))
        .highlight_style(Style::new().bg(Color::Rgb(40, 44, 60)).bold())
        .highlight_symbol("▸ ");

    frame.render_stateful_widget(list, area, &mut app.task_state);
}

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let mut hints: Vec<(&str, &str)> = vec![("q", "quit"), ("Tab/←→", "switch pane")];
    if app.focus == Focus::Tasks {
        hints.push(("↑↓/jk", "select"));
        hints.push(("Space", "toggle"));
    }
    hints.push(("click/scroll", "mouse"));

    let mut spans = Vec::new();
    for (i, (key, action)) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(" │ ", Style::new().fg(DIM)));
        }
        spans.push(Span::styled(*key, Style::new().fg(ACCENT).bold()));
        spans.push(Span::styled(format!(" {action}"), Style::new().fg(DIM)));
    }

    let footer = Paragraph::new(Line::from(spans))
        .block(Block::bordered().border_style(Style::new().fg(DIM)))
        .alignment(Alignment::Center);
    frame.render_widget(footer, area);
}

/// Bordered block whose border lights up when its pane has focus.
fn pane_block(title: &'static str, focused: bool) -> Block<'static> {
    let border_style = if focused {
        Style::new().fg(ACCENT)
    } else {
        Style::new().fg(DIM)
    };
    let title_style = if focused {
        Style::new().fg(ACCENT).bold()
    } else {
        Style::new().fg(Color::Gray)
    };
    Block::bordered()
        .border_style(border_style)
        .title(Span::styled(title, title_style))
}
