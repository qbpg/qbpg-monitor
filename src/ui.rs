use std::{
    collections::{BTreeMap, VecDeque},
    io::{self, IsTerminal},
    panic,
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};

use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols::Marker,
    text::Line,
    widgets::{Axis, Block, Borders, Chart, Clear, Dataset, GraphType, Paragraph, Wrap},
    Frame, Terminal,
};

use crate::{
    collectors::{clean, read, Process, Sampler, Snapshot},
    config::{rgb, Config, THEMES},
    diagnostics::{Diagnostics, Finding},
    history, integrations, process_control,
};

const SECTIONS: [&str; 15] = [
    "overview",
    "cpu",
    "memory",
    "gpu",
    "processes",
    "network",
    "storage",
    "services",
    "containers",
    "security",
    "logs",
    "hardware",
    "history",
    "diagnostics",
    "settings",
];
const PERIODS: [(u64, &str); 5] = [
    (60, "1 min"),
    (300, "5 min"),
    (3600, "1 h"),
    (86400, "24 h"),
    (604800, "7 d"),
];

struct Screen;

impl Screen {
    fn open(mouse: bool) -> io::Result<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(io::Error::other(
                "interactive terminal required; use --json for scripts",
            ));
        }
        enable_raw_mode()?;
        let guard = Self;
        execute!(io::stdout(), EnterAlternateScreen, crossterm::cursor::Hide)?;
        if mouse {
            execute!(io::stdout(), EnableMouseCapture)?;
        }
        Ok(guard)
    }

    fn restore() {
        let _ = disable_raw_mode();
        let _ = execute!(
            io::stdout(),
            DisableMouseCapture,
            LeaveAlternateScreen,
            crossterm::cursor::Show
        );
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        Self::restore();
    }
}

struct App {
    config: Config,
    locales: [BTreeMap<String, String>; 2],
    section: usize,
    row: usize,
    sort: usize,
    period: usize,
    filter: String,
    editing: bool,
    dialog: Option<(String, String)>,
    pending_signal: Option<(Process, i32)>,
    notice: Option<&'static str>,
    snapshot: Option<Snapshot>,
    extension: Option<(usize, Vec<String>)>,
    diagnostics: Diagnostics,
    findings: Vec<Finding>,
    history: VecDeque<history::Point>,
}

impl App {
    fn new(config: Config) -> Self {
        Self {
            config,
            locales: [
                toml::from_str(include_str!("../locales/en.toml")).expect("English catalog"),
                toml::from_str(include_str!("../locales/fr.toml")).expect("French catalog"),
            ],
            section: 0,
            row: 0,
            sort: 1,
            period: 0,
            filter: String::new(),
            editing: false,
            dialog: None,
            pending_signal: None,
            notice: None,
            snapshot: None,
            extension: None,
            diagnostics: Diagnostics::default(),
            findings: Vec::new(),
            history: VecDeque::new(),
        }
    }

    fn tr<'a>(&'a self, key: &'a str) -> &'a str {
        self.locales[usize::from(self.config.lang == "fr")]
            .get(key)
            .map_or(key, String::as_str)
    }

    fn sample(&mut self, snapshot: Snapshot) {
        self.findings = self.diagnostics.update(&snapshot, &self.config);
        self.history.push_back((
            snapshot.timestamp,
            snapshot.cpu.get("cpu").copied(),
            snapshot.memory_percent,
        ));
        while self.history.len() > self.config.history_points {
            self.history.pop_front();
        }
        self.snapshot = Some(snapshot);
    }

    fn switch(&mut self, direction: isize) {
        let section =
            (self.section as isize + direction).rem_euclid(SECTIONS.len() as isize) as usize;
        self.navigate(section);
    }

    fn navigate(&mut self, section: usize) {
        self.section = section;
        self.row = 0;
        self.filter.clear();
        self.notice = None;
    }

    fn settings(&self) -> Vec<(&'static str, String)> {
        let c = &self.config;
        [
            ("settings_lang", c.lang.clone()),
            ("settings_theme", c.theme.clone()),
            ("settings_refresh", c.refresh.to_string()),
            ("settings_width", c.panel_percent.to_string()),
            (
                "settings_mouse",
                self.tr(if c.mouse { "yes" } else { "no" }).into(),
            ),
            (
                "settings_color",
                self.tr(if c.color { "yes" } else { "no" }).into(),
            ),
            ("cpu_limit", c.cpu_alert.to_string()),
            ("memory_limit", c.memory_alert.to_string()),
            ("temp_limit", c.temperature_alert.to_string()),
            ("disk_limit", c.disk_alert.to_string()),
            ("settings_duration", c.alert_seconds.to_string()),
            ("settings_history", c.history_points.to_string()),
        ]
        .into()
    }

    fn adjust(&mut self, direction: i64) {
        let tune = |value: u64, step: i64, min, max| {
            (value as i64 + direction * step).clamp(min, max) as u64
        };
        let c = &mut self.config;
        match self.section {
            12 => {
                self.period =
                    (self.period as i64 + direction).rem_euclid(PERIODS.len() as i64) as usize
            }
            14 => match self.row {
                0 => c.lang = if c.lang == "en" { "fr" } else { "en" }.into(),
                1 => {
                    let theme = THEMES
                        .iter()
                        .position(|theme| *theme == c.theme)
                        .unwrap_or_default();
                    c.theme = THEMES
                        [(theme as i64 + direction).rem_euclid(THEMES.len() as i64) as usize]
                        .into();
                }
                2 => c.refresh = tune(c.refresh, 250, 250, 60_000),
                3 => c.panel_percent = tune(c.panel_percent.into(), 5, 20, 75) as u16,
                4 => c.mouse = !c.mouse,
                5 => c.color = !c.color,
                6 => c.cpu_alert = (c.cpu_alert + direction as f64).clamp(1.0, 100.0),
                7 => c.memory_alert = (c.memory_alert + direction as f64).clamp(1.0, 100.0),
                8 => {
                    c.temperature_alert = (c.temperature_alert + direction as f64).clamp(1.0, 100.0)
                }
                9 => c.disk_alert = (c.disk_alert + direction as f64).clamp(1.0, 100.0),
                10 => c.alert_seconds = tune(c.alert_seconds, 1, 1, 600),
                11 => c.history_points = tune(c.history_points as u64, 60, 60, 10_000) as usize,
                _ => {}
            },
            _ => self.switch(direction as isize),
        }
    }

    fn hint(&self) -> &str {
        match self.section {
            0 | 1 => self.tr("metric_cpu"),
            2 => self.tr("metric_memory"),
            4 => self.tr("process_help"),
            9 => self.tr("metric_security"),
            12 => self.tr("history_help"),
            14 => self.tr("settings_help"),
            _ => self.tr("help"),
        }
    }

    fn rows(&self) -> Vec<String> {
        if self.section == 14 {
            return self
                .settings()
                .into_iter()
                .map(|(key, value)| format!("{}  ·  {}", self.tr(key), value))
                .collect();
        }
        let Some(s) = &self.snapshot else {
            return vec![self.tr("waiting").into()];
        };
        let available = self.tr("unavailable");
        let percent = |value: Option<f64>| {
            value.map_or_else(|| available.to_owned(), |value| format!("{value:.1}%"))
        };
        let throughput = |value: Option<f64>| {
            value.map_or_else(|| "—".into(), |value| format!("{}/s", bytes(value)))
        };
        let extra = self
            .extension
            .as_ref()
            .filter(|(section, _)| *section == self.section)
            .map(|(_, rows)| rows.as_slice())
            .unwrap_or_default();
        let mut rows = match self.section {
            0 => {
                let mut rows = vec![
                    format!("{}  {}", self.tr("cpu"), percent(s.cpu.get("cpu").copied())),
                    format!("{}  {}", self.tr("memory"), percent(s.memory_percent)),
                    format!(
                        "{}  {}",
                        self.tr("load"),
                        s.load.as_deref().unwrap_or(available)
                    ),
                    format!("{}  {}", self.tr("processes"), s.processes.len()),
                    format!("{}  {}", self.tr("network"), s.network.len()),
                    format!("{}  {}", self.tr("storage"), s.mounts.len()),
                ];
                if let Some(available) = s.memory_kib.get("MemAvailable") {
                    rows.push(format!(
                        "MemAvailable  {}",
                        bytes(*available as f64 * 1024.0)
                    ));
                }
                rows.extend(
                    s.sensors
                        .iter()
                        .take(3)
                        .map(|sensor| format!("{}  {:.1} °C", sensor.name, sensor.celsius)),
                );
                for interface in s.network.iter().take(5) {
                    rows.push(format!(
                        "{}  ↓ {}  ↑ {}",
                        interface.name,
                        throughput(interface.receive_bytes_per_second),
                        throughput(interface.send_bytes_per_second)
                    ));
                }
                let mut busiest = s
                    .processes
                    .iter()
                    .filter_map(|task| task.cpu_percent.map(|percent| (percent, task)))
                    .collect::<Vec<_>>();
                busiest.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
                rows.extend(
                    busiest
                        .into_iter()
                        .filter(|(cpu, _)| *cpu > 0.0)
                        .take(5)
                        .map(|(cpu, task)| {
                            format!("CPU  {cpu:>5.1}%  {:>7}  {}", task.pid, task.name)
                        }),
                );
                rows
            }
            1 => {
                let mut rows = vec![
                    s.cpu_model.as_deref().unwrap_or(available).into(),
                    format!(
                        "{}  {}",
                        self.tr("load"),
                        s.load.as_deref().unwrap_or(available)
                    ),
                ];
                rows.extend(
                    s.cpu
                        .iter()
                        .map(|(name, value)| format!("{name:<8} {value:>6.1}%")),
                );
                rows
            }
            2 => {
                let mut rows = vec![format!(
                    "{}  {}",
                    self.tr("usage"),
                    percent(s.memory_percent)
                )];
                rows.extend(
                    s.memory_kib.iter().map(|(name, value)| {
                        format!("{name:<22} {}", bytes(*value as f64 * 1024.0))
                    }),
                );
                rows.extend(
                    s.memory_counts
                        .iter()
                        .map(|(name, value)| format!("{name:<22} {value}")),
                );
                if let Some(pressure) = &s.memory_pressure {
                    rows.push(format!("PSI  {pressure}"));
                }
                rows
            }
            3 => s.graphics.clone(),
            4 => {
                let mut processes = s.processes.iter().collect::<Vec<_>>();
                match self.sort {
                    1 => processes.sort_by(|a, b| {
                        b.cpu_percent
                            .unwrap_or(-1.0)
                            .total_cmp(&a.cpu_percent.unwrap_or(-1.0))
                    }),
                    2 => processes.sort_by_key(|task| std::cmp::Reverse(task.memory_kib)),
                    _ => {}
                }
                processes
                    .into_iter()
                    .map(|p| {
                        format!(
                            "{:>7} {:>7}  {:<2} {:>8} {:>10}   {}",
                            p.pid,
                            p.parent,
                            p.state,
                            p.cpu_percent
                                .map_or_else(|| "—".into(), |cpu| format!("{cpu:.1}%")),
                            p.memory_kib
                                .map_or_else(|| "—".into(), |value| bytes(value as f64 * 1024.0)),
                            p.name,
                        )
                    })
                    .collect()
            }
            5 => s
                .network
                .iter()
                .map(|interface| {
                    format!(
                        "{:<12} ↓ {}   ↑ {}   Σ ↓ {}   ↑ {}   PKT ↓ {} ↑ {}   ERR {}   DROP {}",
                        interface.name,
                        throughput(interface.receive_bytes_per_second),
                        throughput(interface.send_bytes_per_second),
                        bytes(interface.received as f64),
                        bytes(interface.sent as f64),
                        interface.received_packets,
                        interface.sent_packets,
                        interface.errors,
                        interface.dropped,
                    )
                })
                .collect(),
            6 => {
                let mut rows = s
                    .storage
                    .iter()
                    .map(|disk| {
                        format!(
                            "{:<12} R {}   W {}   {} IOPS   {}",
                            disk.name,
                            throughput(disk.read_bytes_per_second),
                            throughput(disk.write_bytes_per_second),
                            disk.operations_per_second
                                .map_or_else(|| "—".into(), |value| format!("{value:.1}")),
                            percent(disk.busy_percent),
                        )
                    })
                    .collect::<Vec<_>>();
                rows.extend(s.mounts.iter().map(|mount| {
                    format!(
                        "{}  [{}]  {} / {}   {:.1}%   inodes {} / {}",
                        mount.path,
                        mount.filesystem,
                        bytes(mount.available_bytes as f64),
                        bytes(mount.total_bytes as f64),
                        mount.used_percent,
                        mount.available_inodes,
                        mount.total_inodes,
                    )
                }));
                rows
            }
            8 | 9 | 11 => {
                let keys: &[&str] = match self.section {
                    8 => &["cgroup"],
                    9 => &["apparmor", "selinux"],
                    _ => &[
                        "architecture",
                        "kernel",
                        "host_uptime",
                        "os",
                        "board",
                        "bios",
                    ],
                };
                let mut rows = keys
                    .iter()
                    .filter_map(|key| s.facts.get(*key).map(|value| format!("{key}  {value}")))
                    .collect::<Vec<_>>();
                if self.section == 11 {
                    rows.extend(
                        s.sensors
                            .iter()
                            .map(|sensor| format!("{}  {:.1} °C", sensor.name, sensor.celsius)),
                    );
                }
                rows
            }
            12 => {
                let seconds = PERIODS[self.period].0;
                let cutoff = s.timestamp.saturating_sub(seconds);
                self.history
                    .iter()
                    .rev()
                    .take_while(|point| point.0 >= cutoff)
                    .map(|(time, cpu, memory)| {
                        format!(
                            "{:>6}s   CPU {:>8}   RAM {:>8}",
                            s.timestamp.saturating_sub(*time),
                            percent(*cpu),
                            percent(*memory)
                        )
                    })
                    .collect()
            }
            13 => {
                if self.findings.is_empty() {
                    vec![self.tr("empty_findings").into()]
                } else {
                    self.findings
                        .iter()
                        .map(|finding| {
                            format!(
                                "{} {:.1}{}  {}",
                                finding.target,
                                finding.value,
                                if finding.kind == "temperature_alert" {
                                    " °C"
                                } else {
                                    "%"
                                },
                                self.tr(finding.kind)
                            )
                        })
                        .collect()
                }
            }
            _ => Vec::new(),
        };
        rows.extend(extra.iter().cloned());
        if rows.is_empty() {
            rows.push(available.into());
        }
        let filters = self.filter.to_lowercase();
        let terms = filters.split_whitespace().collect::<Vec<_>>();
        rows.retain(|row| {
            let row = row.to_lowercase();
            terms.iter().all(|term| row.contains(term))
        });
        rows
    }

    fn selected_process(&self, row: &str) -> Option<&Process> {
        let pid = row.split_whitespace().next()?.parse::<u32>().ok()?;
        self.snapshot
            .as_ref()?
            .processes
            .iter()
            .find(|task| task.pid == pid)
    }

    fn detail(&self, row: &str) -> String {
        if self.section == 4 {
            if let Some(pid) = row
                .split_whitespace()
                .next()
                .and_then(|field| field.parse::<u32>().ok())
            {
                if let Some(task) = self
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.processes.iter().find(|task| task.pid == pid))
                {
                    let command = read(format!("/proc/{pid}/cmdline"))
                        .map(|value| clean(&value.replace('\0', " ")))
                        .unwrap_or_else(|| self.tr("unavailable").into());
                    let cgroups = read(format!("/proc/{pid}/cgroup"))
                        .map(|value| clean(&value.replace('\n', " | ")))
                        .unwrap_or_default();
                    return format!(
                        "{row}\n\n{} {}  ·  nice {}\n{}  {command}\n{cgroups}",
                        self.tr("threads"),
                        task.threads,
                        task.nice,
                        self.tr("command")
                    );
                }
            }
        }
        format!("{row}\n\n{}", self.hint())
    }

    fn palette(&self) -> (Color, Color, Color) {
        if !self.config.color {
            return (Color::Reset, Color::Reset, Color::Reset);
        }
        match self.config.theme.as_str() {
            "monochrome" => (Color::Black, Color::White, Color::Gray),
            "contrast" => (Color::Black, Color::Yellow, Color::White),
            "midnight" => (
                Color::Rgb(11, 16, 29),
                Color::Rgb(139, 165, 255),
                Color::White,
            ),
            "amoled" => (Color::Black, Color::Rgb(168, 85, 247), Color::White),
            "custom" => {
                let color =
                    |hex: &str| rgb(hex).map_or(Color::Reset, |(r, g, b)| Color::Rgb(r, g, b));
                (
                    color(&self.config.custom_background),
                    color(&self.config.custom_accent),
                    color(&self.config.custom_text),
                )
            }
            _ => (
                Color::Rgb(12, 8, 18),
                Color::Rgb(168, 85, 247),
                Color::Rgb(230, 225, 238),
            ),
        }
    }

    fn draw(&self, frame: &mut Frame, rows: &[String]) -> View {
        let area = frame.area();
        let (bg, accent, fg) = self.palette();
        let normal = Style::default().fg(fg).bg(bg);
        let highlight = normal.fg(accent).add_modifier(Modifier::BOLD);
        frame.render_widget(Block::default().style(normal), area);
        let bands = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(if area.width >= 90 { 2 } else { 1 }),
            Constraint::Min(0),
            Constraint::Length(2),
        ])
        .split(area);
        let title = format!(
            " qbpg-monitor  /  {}  [{:02}/{:02}]",
            self.tr(SECTIONS[self.section]),
            self.section + 1,
            SECTIONS.len()
        );
        frame.render_widget(Paragraph::new(title).style(highlight), bands[0]);
        let tabs = self.draw_tabs(frame, bands[1], normal, highlight);
        let body = bands[2];
        let wide = area.width >= 96;
        let panels = Layout::default()
            .direction(if wide {
                Direction::Horizontal
            } else {
                Direction::Vertical
            })
            .constraints(if wide {
                vec![
                    Constraint::Percentage(100 - self.config.panel_percent),
                    Constraint::Percentage(self.config.panel_percent),
                ]
            } else {
                vec![
                    Constraint::Min(0),
                    Constraint::Length(if area.height >= 23 { 7 } else { 0 }),
                ]
            })
            .split(body);
        let title = if self.section == 12 {
            self.tr("history")
        } else {
            self.tr(SECTIONS[self.section])
        };
        let block = Block::default()
            .title(format!(" {title} "))
            .borders(Borders::ALL)
            .border_style(normal.fg(accent));
        let list = block.inner(panels[0]);
        frame.render_widget(block, panels[0]);
        let header = usize::from(self.section == 4 && list.height > 1);
        let height = (list.height as usize).saturating_sub(header);
        let selected = self.row.min(rows.len().saturating_sub(1));
        let start = selected.saturating_sub(height.saturating_sub(1));
        let mut lines = Vec::new();
        if header == 1 {
            lines.push(Line::styled(self.tr("process_header"), highlight));
        }
        if rows.is_empty() {
            lines.push(Line::styled(self.tr("no_matches"), normal));
        } else {
            lines.extend(
                rows.iter()
                    .enumerate()
                    .skip(start)
                    .take(height)
                    .map(|(index, row)| {
                        let style = if index == selected {
                            highlight.add_modifier(Modifier::REVERSED)
                        } else {
                            normal
                        };
                        Line::styled(row.as_str(), style)
                    }),
            );
        }
        frame.render_widget(Paragraph::new(lines), list);
        if panels[1].height > 0 {
            self.draw_side(frame, panels[1], rows.get(selected), normal, highlight);
        }

        let status = if self.editing {
            format!(
                " {}: {}\n {}",
                self.tr("search"),
                self.filter,
                self.tr("filter_hint")
            )
        } else if let Some(notice) = self.notice {
            format!(" {}\n {}", self.tr(notice), self.tr("help"))
        } else {
            format!(" {}\n {}", self.hint(), self.tr("help"))
        };
        frame.render_widget(Paragraph::new(status).style(normal), bands[3]);
        if let Some((title, contents)) = &self.dialog {
            let popup = Rect::new(
                area.x + area.width / 10,
                area.y + area.height / 5,
                area.width - 2 * (area.width / 10),
                area.height - 2 * (area.height / 5),
            );
            frame.render_widget(Clear, popup);
            frame.render_widget(
                Paragraph::new(contents.as_str())
                    .style(normal)
                    .wrap(Wrap { trim: false })
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(highlight)
                            .title(format!(" {title} · Esc ")),
                    ),
                popup,
            );
        }
        View {
            list,
            start,
            header,
            height,
            tabs,
        }
    }

    fn draw_tabs(
        &self,
        frame: &mut Frame,
        area: Rect,
        normal: Style,
        highlight: Style,
    ) -> Vec<(Rect, usize)> {
        let count = if area.width >= 90 { SECTIONS.len() } else { 5 };
        let start = if count == SECTIONS.len() {
            0
        } else {
            (self.section + SECTIONS.len() - 2) % SECTIONS.len()
        };
        let mut positions = Vec::new();
        let (mut x, mut y) = (area.x, area.y);
        for offset in 0..count {
            let index = (start + offset) % SECTIONS.len();
            let label = format!(" {} ", self.tr(SECTIONS[index]));
            let width = label.chars().count() as u16;
            if x.saturating_add(width) > area.right() {
                x = area.x;
                y = y.saturating_add(1);
            }
            if y >= area.bottom() || width > area.width {
                break;
            }
            let region = Rect::new(x, y, width, 1);
            let style = if index == self.section {
                highlight.add_modifier(Modifier::REVERSED)
            } else {
                normal
            };
            frame.render_widget(Paragraph::new(label).style(style), region);
            positions.push((region, index));
            x = x.saturating_add(width);
        }
        positions
    }

    fn draw_side(
        &self,
        frame: &mut Frame,
        area: Rect,
        row: Option<&String>,
        normal: Style,
        highlight: Style,
    ) {
        let block = Block::default()
            .title(format!(" {} ", self.tr("details")))
            .borders(Borders::ALL)
            .border_style(highlight);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        if matches!(self.section, 0 | 1 | 2 | 12) {
            if matches!(self.section, 0 | 12) && inner.height >= 10 {
                let halves = Layout::vertical([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)])
                    .split(inner);
                self.draw_trend(frame, halves[0], true, highlight);
                self.draw_trend(frame, halves[1], false, highlight);
            } else {
                self.draw_trend(frame, inner, self.section != 2, highlight);
            }
        } else {
            let text = row.map_or_else(
                || self.hint().to_owned(),
                |value| format!("{value}\n\n{}", self.hint()),
            );
            frame.render_widget(
                Paragraph::new(text)
                    .style(normal)
                    .wrap(Wrap { trim: false }),
                inner,
            );
        }
    }

    fn draw_trend(&self, frame: &mut Frame, area: Rect, cpu: bool, style: Style) {
        let (seconds, period) = PERIODS[if self.section == 12 { self.period } else { 0 }];
        let latest = self.history.back().map_or(0, |sample| sample.0);
        let cutoff = latest.saturating_sub(seconds);
        let data = self
            .history
            .iter()
            .filter(|sample| (cutoff..=latest).contains(&sample.0))
            .filter_map(|sample| {
                (if cpu { sample.1 } else { sample.2 })
                    .map(|value| (-((latest - sample.0) as f64), value))
            })
            .collect::<Vec<_>>();
        let value = data
            .last()
            .map_or_else(|| "—".into(), |(_, value)| format!("{value:.1}%"));
        let title = format!(
            " {}  {value}  ·  {period} ",
            self.tr(if cpu { "cpu" } else { "memory" })
        );
        let division = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(area);
        frame.render_widget(Paragraph::new(title).style(style), division[0]);
        if division[1].height < 3 || division[1].width < 10 || data.is_empty() {
            return;
        }
        let span = data.first().map_or(5.0, |(x, _)| (-x).max(5.0));
        let maximum = data
            .iter()
            .fold(10.0_f64, |highest, (_, value)| highest.max(*value));
        let ceiling = (maximum / 10.0).ceil() * 10.0;
        let dataset = Dataset::default()
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(style)
            .data(&data);
        let chart = Chart::new(vec![dataset])
            .x_axis(
                Axis::default()
                    .bounds([-span, 0.0])
                    .labels([format!("-{span:.0}s"), "0s".into()]),
            )
            .y_axis(
                Axis::default()
                    .bounds([0.0, ceiling])
                    .labels(["0%".into(), format!("{ceiling:.0}%")]),
            );
        frame.render_widget(chart, division[1]);
    }
}

#[derive(Default)]
struct View {
    list: Rect,
    start: usize,
    header: usize,
    height: usize,
    tabs: Vec<(Rect, usize)>,
}

fn bytes(value: f64) -> String {
    let mut amount = value;
    for unit in ["B", "KiB", "MiB", "GiB", "TiB"] {
        if amount < 1024.0 || unit == "TiB" {
            return format!("{amount:.1} {unit}");
        }
        amount /= 1024.0;
    }
    unreachable!()
}

pub fn run(config: Config) -> io::Result<()> {
    let interrupted = Arc::new(AtomicBool::new(false));
    for signal in [
        signal_hook::consts::SIGINT,
        signal_hook::consts::SIGTERM,
        signal_hook::consts::SIGHUP,
    ] {
        signal_hook::flag::register(signal, Arc::clone(&interrupted))?;
    }
    let previous_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        Screen::restore();
        previous_hook(info);
    }));
    let _screen = Screen::open(config.mouse)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let refresh = Arc::new(AtomicU64::new(config.refresh));
    let active = Arc::new(AtomicUsize::new(0));
    let (sample_tx, sample_rx) = mpsc::sync_channel(2);
    let (extra_tx, extra_rx) = mpsc::sync_channel(1);

    {
        let refresh = Arc::clone(&refresh);
        thread::spawn(move || {
            let mut sampler = Sampler::default();
            loop {
                let started = Instant::now();
                match sample_tx.try_send(sampler.sample()) {
                    Ok(()) | Err(mpsc::TrySendError::Full(_)) => {}
                    Err(mpsc::TrySendError::Disconnected(_)) => return,
                }
                thread::sleep(
                    Duration::from_millis(refresh.load(Ordering::Relaxed))
                        .saturating_sub(started.elapsed()),
                );
            }
        });
    }
    {
        let active = Arc::clone(&active);
        let interrupted = Arc::clone(&interrupted);
        thread::spawn(move || {
            let mut last = None;
            while !interrupted.load(Ordering::Relaxed) {
                let section = active.load(Ordering::Relaxed);
                if matches!(section, 1..=3 | 5 | 7..=11)
                    && last.is_none_or(|(previous, time): (usize, Instant)| {
                        previous != section || time.elapsed() >= Duration::from_secs(5)
                    })
                {
                    if extra_tx
                        .send((section, integrations::collect(section)))
                        .is_err()
                    {
                        return;
                    }
                    last = Some((section, Instant::now()));
                }
                thread::sleep(Duration::from_millis(200));
            }
        });
    }

    let mut mouse_enabled = config.mouse;
    let mut app = App::new(config);
    let mut rows = app.rows();
    let mut view = View::default();
    let mut dirty = true;
    while !interrupted.load(Ordering::Relaxed) {
        for snapshot in sample_rx.try_iter().take(2) {
            app.sample(snapshot);
            dirty = true;
        }
        if let Ok(extra) = extra_rx.try_recv() {
            app.extension = Some(extra);
            dirty = true;
        }
        if dirty {
            rows = app.rows();
            app.row = app.row.min(rows.len().saturating_sub(1));
            terminal.draw(|frame| view = app.draw(frame, &rows))?;
            dirty = false;
        }
        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        dirty = true;
        match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if key.modifiers.contains(event::KeyModifiers::CONTROL)
                    && key.code == KeyCode::Char('c')
                {
                    break;
                }
                if app.dialog.is_some() {
                    if let Some((task, signal)) = &app.pending_signal {
                        if key.code == KeyCode::Char('y') {
                            app.notice = Some(if process_control::send(task, *signal).is_ok() {
                                "signal_sent"
                            } else {
                                "signal_failed"
                            });
                            app.pending_signal = None;
                            app.dialog = None;
                        } else if key.code == KeyCode::Esc {
                            app.pending_signal = None;
                            app.dialog = None;
                        }
                    } else if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::F(1)) {
                        app.dialog = None;
                    }
                    continue;
                }
                if app.editing {
                    match key.code {
                        KeyCode::Esc => {
                            app.editing = false;
                            app.filter.clear();
                        }
                        KeyCode::Enter => app.editing = false,
                        KeyCode::Backspace => {
                            app.filter.pop();
                        }
                        KeyCode::Char(ch) if !ch.is_control() && app.filter.len() < 256 => {
                            app.filter.push(ch)
                        }
                        _ => {}
                    }
                    app.row = 0;
                    continue;
                }
                match key.code {
                    KeyCode::Char('q' | 'Q') => break,
                    KeyCode::Tab => app.switch(1),
                    KeyCode::BackTab => app.switch(-1),
                    KeyCode::Left => app.adjust(-1),
                    KeyCode::Right => app.adjust(1),
                    KeyCode::Up => app.row = app.row.saturating_sub(1),
                    KeyCode::Down => app.row = app.row.saturating_add(1),
                    KeyCode::PageUp => app.row = app.row.saturating_sub(view.height.max(1)),
                    KeyCode::PageDown => app.row = app.row.saturating_add(view.height.max(1)),
                    KeyCode::Home => app.row = 0,
                    KeyCode::End => app.row = rows.len().saturating_sub(1),
                    KeyCode::Char('/') if app.section != 14 => {
                        app.editing = true;
                        app.row = 0;
                    }
                    KeyCode::Esc => {
                        app.filter.clear();
                        app.notice = None;
                    }
                    KeyCode::F(1) => {
                        app.dialog = Some((
                            app.tr("details").into(),
                            format!("{}\n\n{}", app.tr("keys_help"), app.hint()),
                        ))
                    }
                    KeyCode::Enter if app.section != 14 => {
                        if let Some(row) = rows.get(app.row) {
                            app.dialog = Some((app.tr("details").into(), app.detail(row)));
                        }
                    }
                    KeyCode::Char('c' | 'm' | 'p') if app.section == 4 => {
                        app.sort = match key.code {
                            KeyCode::Char('c') => 1,
                            KeyCode::Char('m') => 2,
                            _ => 0,
                        };
                        app.row = 0;
                    }
                    KeyCode::Char('s' | 'S') if app.section == 14 => {
                        app.notice = Some(if app.config.save().is_ok() {
                            "saved"
                        } else {
                            "save_failed"
                        })
                    }
                    KeyCode::Char('e' | 'j') if app.section == 12 => {
                        match history::export(&app.history, key.code == KeyCode::Char('j')) {
                            Ok(path) => {
                                app.dialog = Some((
                                    app.tr("export_saved").into(),
                                    clean(&path.display().to_string()),
                                ))
                            }
                            Err(_) => app.notice = Some("export_failed"),
                        }
                    }
                    KeyCode::Char('t' | 'z' | 'r') if app.section == 4 => {
                        if let Some(task) = rows
                            .get(app.row)
                            .and_then(|row| app.selected_process(row))
                            .cloned()
                        {
                            let (signal, name) = match key.code {
                                KeyCode::Char('z') => (libc::SIGSTOP, "SIGSTOP"),
                                KeyCode::Char('r') => (libc::SIGCONT, "SIGCONT"),
                                _ => (libc::SIGTERM, "SIGTERM"),
                            };
                            app.dialog = Some((
                                app.tr("signal_title").into(),
                                format!(
                                    "{name} → {} ({})\n\n{}",
                                    task.name,
                                    task.pid,
                                    app.tr("signal_confirm")
                                ),
                            ));
                            app.pending_signal = Some((task, signal));
                        }
                    }
                    _ => {}
                }
            }
            Event::Mouse(mouse) if app.config.mouse && app.dialog.is_none() => match mouse.kind {
                MouseEventKind::ScrollUp => app.row = app.row.saturating_sub(3),
                MouseEventKind::ScrollDown => app.row = app.row.saturating_add(3),
                MouseEventKind::Down(_)
                    if mouse.column >= view.list.x
                        && mouse.column < view.list.x.saturating_add(view.list.width)
                        && mouse.row >= view.list.y.saturating_add(view.header as u16)
                        && mouse.row < view.list.y.saturating_add(view.list.height) =>
                {
                    app.row = view.start + usize::from(mouse.row - view.list.y) - view.header;
                }
                MouseEventKind::Down(_) => {
                    if let Some((_, section)) = view.tabs.iter().find(|(rect, _)| {
                        mouse.row == rect.y && (rect.x..rect.right()).contains(&mouse.column)
                    }) {
                        app.navigate(*section);
                    }
                }
                _ => {}
            },
            _ => {}
        }
        if mouse_enabled != app.config.mouse {
            if app.config.mouse {
                execute!(io::stdout(), EnableMouseCapture)?;
            } else {
                execute!(io::stdout(), DisableMouseCapture)?;
            }
            mouse_enabled = app.config.mouse;
        }
        active.store(app.section, Ordering::Relaxed);
        refresh.store(app.config.refresh, Ordering::Relaxed);
    }
    interrupted.store(true, Ordering::Relaxed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    #[test]
    fn catalogs_and_small_layouts() {
        let mut app = App::new(Config::default());
        assert_eq!(
            app.locales[0].keys().collect::<Vec<_>>(),
            app.locales[1].keys().collect::<Vec<_>>()
        );
        for (width, height) in [(1, 1), (40, 10), (80, 24), (140, 44)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            for section in 0..SECTIONS.len() {
                app.section = section;
                terminal
                    .draw(|frame| {
                        app.draw(frame, &app.rows());
                    })
                    .unwrap();
            }
        }
    }

    #[test]
    fn wraps_sections_in_both_directions() {
        let mut app = App::new(Config::default());
        app.switch(-1);
        assert_eq!(app.section, 14);
        app.switch(1);
        assert_eq!(app.section, 0);
    }
}
