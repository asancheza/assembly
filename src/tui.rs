use crate::{
    Result,
    catalog::{self, LESSONS, Lesson},
};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};
use std::{
    io::{self, Write},
    path::PathBuf,
    time::{Duration, Instant},
};

const TABS: [&str; 8] = [
    "Lesson",
    "Steps",
    "Source",
    "Runtime",
    "Run",
    "Foundations",
    "C equivalent",
    "Syscalls",
];

#[derive(Default)]
struct State {
    query: String,
    searching: bool,
    selected: usize,
    tab: usize,
    scroll: u16,
}

impl State {
    fn filtered(&self) -> Vec<&'static Lesson> {
        LESSONS.iter().filter(|l| l.matches(&self.query)).collect()
    }
    fn move_by(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.filtered().len().saturating_sub(1));
        self.scroll = 0;
    }
    fn text(&self, lesson: &Lesson) -> String {
        match self.tab {
            1 => crate::parts::for_lesson(lesson)
                .iter()
                .enumerate()
                .map(|(index, part)| {
                    format!(
                        "PART {} / {}\n\n{}\n\n{}:{}-{} (fragment, not standalone)\n\n{}\n",
                        index + 1,
                        part.title,
                        part.explanation,
                        part.file,
                        part.start_line,
                        part.end_line,
                        part.code
                    )
                })
                .collect::<Vec<_>>()
                .join("\n----------------------------------------\n\n"),
            2 => lesson.source.into(),
            3 => catalog::RUNTIME.into(),
            4 => format!(
                "LINUX x86-64 ONLY\n\nBuild all lesson binaries from the project root:\n{}\n\nRun manually:\n{}\n\nExpected behavior (not live output):\n{}\n\nLIMITS / SIDE EFFECTS\n{}\n\nResh opens a LOCAL shell, not a Linux emulator or sandbox.\nNo lesson command is sent automatically.",
                lesson.build, lesson.run, lesson.expected, lesson.limits
            ),
            5 => catalog::FOUNDATIONS.into(),
            6 => format!(
                "C EQUIVALENT / LINUX x86-64\n\nBuild: make c\nRun: use the Run recipe with ./build/c/ instead of ./build/.\nRequires common.h; libc startup differs from assembly _start.\n\nexamples/c/{}.c\n\n{}\n\nSHARED HELPERS / examples/c/common.h\n\n{}",
                lesson.id, lesson.c_source, crate::syscalls::C_RUNTIME
            ),
            7 => format!(
                "SYSCALL MAP\n\n{}\n\nC COMPARISON\n{}\n\n{}",
                crate::syscalls::ABI_NOTES,
                crate::syscalls::C_NOTES,
                crate::syscalls::for_lesson(lesson).iter().map(|call| format!(
                    "{} / rax = {}\n{}\n\nARGUMENTS\n{}\n\nRESULT\n{}\n\nERRORS AND CONTROL FLOW\n{}\n",
                    call.name, call.number, call.purpose,
                    if call.arguments.is_empty() { "No arguments.".into() } else { call.arguments.join("\n") },
                    call.result, call.errors
                )).collect::<Vec<_>>().join("\n----------------------------------------\n\n")
            ),
            _ => format!(
                "{} / {}\n\n{}\n\n{}\n\nWALKTHROUGH\n{}\n\nSYSCALLS\n{}\n\nCONCEPTS\n{}\n\nLIMITS / SIDE EFFECTS\n{}\n\nTRY IT YOURSELF\n{}",
                lesson.category,
                lesson.level,
                lesson.summary,
                lesson.explanation,
                lesson
                    .steps
                    .iter()
                    .enumerate()
                    .map(|(i, s)| format!("{}. {s}", i + 1))
                    .collect::<Vec<_>>()
                    .join("\n\n"),
                lesson.syscalls.join(", "),
                lesson.concepts.join(", "),
                lesson.limits,
                lesson.exercise
            ),
        }
    }
}

pub fn run(allow_terminal: bool, workspace: PathBuf) -> Result<()> {
    let mut terminal = ratatui::init();
    let result = browse(&mut terminal, allow_terminal, workspace);
    ratatui::restore();
    result
}

fn browse(terminal: &mut DefaultTerminal, allow_terminal: bool, workspace: PathBuf) -> Result<()> {
    let mut state = State::default();
    let mut notice = String::new();
    loop {
        let lessons = state.filtered();
        terminal.draw(|frame| {
            let outer = Layout::vertical([Constraint::Length(3), Constraint::Min(5), Constraint::Length(3)]).split(frame.area());
            let title = format!(" ASSEMBLY / {} Linux commands / NASM x86-64     host: {}/{} ", LESSONS.len(), std::env::consts::OS, std::env::consts::ARCH);
            frame.render_widget(Paragraph::new(title).style(Style::default().fg(Color::Green)).block(Block::default().borders(Borders::BOTTOM)), outer[0]);
            let columns = Layout::default().direction(Direction::Horizontal).constraints([Constraint::Percentage(27), Constraint::Percentage(73)]).split(outer[1]);
            let items: Vec<_> = lessons.iter().map(|l| ListItem::new(format!("{:<10} {}", l.id, l.category))).collect();
            let mut list_state = ListState::default().with_selected((!lessons.is_empty()).then_some(state.selected));
            frame.render_stateful_widget(List::new(items).block(Block::bordered().title(format!(" / {}{} ", state.query, if state.searching { "_" } else { "" })))
                .highlight_style(Style::default().bg(Color::DarkGray).fg(Color::Green).add_modifier(Modifier::BOLD)), columns[0], &mut list_state);
            let text = lessons.get(state.selected).map(|lesson| state.text(lesson)).unwrap_or_else(|| "No matching commands. Press / to change your search.".into());
            let tabs = TABS.iter().enumerate().map(|(i, name)| if i == state.tab { format!("[{name}]") } else { name.to_string() }).collect::<Vec<_>>().join("  ");
            let paragraph = Paragraph::new(text).block(Block::bordered().title(Line::from(tabs))).scroll((state.scroll, 0));
            if state.tab == 2 || state.tab == 3 || state.tab == 6 {
                frame.render_widget(paragraph, columns[1]);
            } else {
                frame.render_widget(paragraph.wrap(Wrap { trim: false }), columns[1]);
            }
            frame.render_widget(Paragraph::new(format!("j/k select | Tab sections | PgUp/PgDn scroll | / search | t terminal | q quit\n{notice}"))
                .style(Style::default().fg(Color::Gray)), outer[2]);
        })?;
        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Ok(());
        }
        if state.searching {
            match key.code {
                KeyCode::Esc | KeyCode::Enter => state.searching = false,
                KeyCode::Backspace => {
                    state.query.pop();
                    state.selected = 0;
                    state.scroll = 0;
                }
                KeyCode::Char(c) => {
                    state.query.push(c);
                    state.selected = 0;
                    state.scroll = 0;
                }
                _ => {}
            }
            continue;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
            KeyCode::Down | KeyCode::Char('j') => state.move_by(1),
            KeyCode::Up | KeyCode::Char('k') => state.move_by(-1),
            KeyCode::Char('/') => state.searching = true,
            KeyCode::Tab | KeyCode::Right => { state.tab = (state.tab + 1) % TABS.len(); state.scroll = 0; },
            KeyCode::BackTab | KeyCode::Left => { state.tab = (state.tab + TABS.len() - 1) % TABS.len(); state.scroll = 0; },
            KeyCode::PageDown => state.scroll = state.scroll.saturating_add(12),
            KeyCode::PageUp => state.scroll = state.scroll.saturating_sub(12),
            KeyCode::Home => state.scroll = 0,
            KeyCode::Char('t') if allow_terminal => {
                terminal.clear()?;
                terminal.show_cursor()?;
                let result = local_terminal(workspace.clone());
                terminal.hide_cursor()?;
                terminal.clear()?;
                notice = match result {
                    Ok(code) => format!("Local Resh terminal closed (status {code})."),
                    Err(error) => format!("Terminal error: {error}"),
                };
            },
            KeyCode::Char('t') => notice = "Execution is off. Restart with `assembly tui --terminal` to opt in to a real local shell.".into(),
            _ => {}
        }
    }
}

fn local_terminal(workspace: PathBuf) -> Result<u32> {
    print!("\r\nResh local shell: current user permissions, NOT a sandbox or Linux emulator.\r\n");
    print!("No command is preloaded. Ctrl-] closes the PTY and returns to the catalog.\r\n");
    print!(
        "Host: {}/{}. Maximum session: 30 minutes.\r\n\r\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    io::stdout().flush()?;
    let (cols, rows) = crossterm::terminal::size()?;
    let size = |cols: u16, rows: u16| resh_core::Size {
        cols: cols.clamp(2, 500),
        rows: rows.clamp(1, 200),
    };
    let mut session = resh_core::Session::spawn(
        &resh_core::Shell {
            program: "/bin/sh".into(),
            args: vec!["-i".into()],
            cwd: workspace,
        },
        size(cols, rows),
    )?;
    let started = Instant::now();
    let mut stdout = io::stdout().lock();
    loop {
        while let Ok(output) = session.output.try_recv() {
            match output {
                resh_core::Event::Output(bytes) => {
                    stdout.write_all(&bytes)?;
                    stdout.flush()?;
                }
                resh_core::Event::Exit(code) => return Ok(code),
                resh_core::Event::Error => return Err("Resh PTY I/O or cleanup failed".into()),
            }
        }
        if session.output.is_closed() {
            return Err("Resh PTY closed without an exit event".into());
        }
        if started.elapsed() > Duration::from_secs(1800) {
            return Err("30-minute terminal lifetime reached".into());
        }
        if event::poll(Duration::from_millis(10))? {
            // A typing burst should not consume one bounded Resh queue slot per key.
            let mut input = Vec::new();
            loop {
                match event::read()? {
                    Event::Resize(cols, rows) => session.resize(size(cols, rows))?,
                    Event::Key(key) if key.kind != KeyEventKind::Release => {
                        if key.modifiers.contains(KeyModifiers::CONTROL)
                            && matches!(key.code, KeyCode::Char(']' | '5'))
                        {
                            session.close();
                            while let Ok(event) = session.output.try_recv() {
                                if matches!(event, resh_core::Event::Error) {
                                    return Err("Resh PTY cleanup failed".into());
                                }
                            }
                            return Ok(0);
                        }
                        if let Some(bytes) = key_bytes(key) {
                            if input.len() + bytes.len() > resh_core::MAX_INPUT {
                                session.input(std::mem::take(&mut input))?;
                            }
                            input.extend(bytes);
                        }
                    }
                    _ => {}
                }
                if !event::poll(Duration::ZERO)? {
                    break;
                }
            }
            if !input.is_empty() {
                session.input(input)?;
            }
        }
    }
}

fn key_bytes(key: KeyEvent) -> Option<Vec<u8>> {
    let bytes = match key.code {
        KeyCode::Char(c) if key.modifiers.contains(KeyModifiers::CONTROL) && c.is_ascii() => {
            // Crossterm decodes legacy control bytes 0x1c..0x1f as Ctrl-4..7.
            vec![match c {
                '4'..='7' => c as u8 - b'4' + 0x1c,
                _ => c as u8 & 0x1f,
            }]
        }
        KeyCode::Char(c) => c.to_string().into_bytes(),
        KeyCode::Enter => vec![b'\r'],
        KeyCode::Backspace => vec![127],
        KeyCode::Tab => vec![b'\t'],
        KeyCode::BackTab => b"\x1b[Z".to_vec(),
        KeyCode::Esc => vec![27],
        KeyCode::Up => b"\x1b[A".to_vec(),
        KeyCode::Down => b"\x1b[B".to_vec(),
        KeyCode::Right => b"\x1b[C".to_vec(),
        KeyCode::Left => b"\x1b[D".to_vec(),
        KeyCode::Home => b"\x1b[H".to_vec(),
        KeyCode::End => b"\x1b[F".to_vec(),
        KeyCode::Delete => b"\x1b[3~".to_vec(),
        KeyCode::PageUp => b"\x1b[5~".to_vec(),
        KeyCode::PageDown => b"\x1b[6~".to_vec(),
        _ => return None,
    };
    if key.modifiers.contains(KeyModifiers::ALT) && key.code != KeyCode::Esc {
        Some([vec![27], bytes].concat())
    } else {
        Some(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_handles_empty_search_and_wraps_safely() {
        let mut state = State::default();
        state.move_by(-1);
        assert_eq!(state.selected, 0);
        state.move_by(100);
        assert_eq!(state.selected, LESSONS.len() - 1);
        state.query = "no-such-command".into();
        state.move_by(1);
        assert!(state.filtered().is_empty());
        assert_eq!(state.selected, 0);
    }
    #[test]
    fn terminal_keys_include_real_control_bytes() {
        assert_eq!(
            key_bytes(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Some(vec![3])
        );
        assert_eq!(
            key_bytes(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)),
            Some(b"\x1b[D".to_vec())
        );
        assert_eq!(
            key_bytes(KeyEvent::new(KeyCode::Char('5'), KeyModifiers::CONTROL)),
            Some(vec![0x1d])
        );
        assert_eq!(
            key_bytes(KeyEvent::new(KeyCode::Char('é'), KeyModifiers::NONE)),
            Some("é".as_bytes().to_vec())
        );
    }
}
