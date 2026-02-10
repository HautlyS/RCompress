use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, ListState, Paragraph},
    Frame, Terminal,
};
use rcompress_core::*;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

#[allow(dead_code)]
enum Screen {
    Main,
    Browser,
    Settings,
    Processing,
}

enum InputMode {
    Normal,
    Editing,
}

struct App {
    exit: bool,
    screen: Screen,
    input_mode: InputMode,
    input_path: String,
    input_cursor: usize,
    quality: u8,
    format_index: usize,
    formats: Vec<&'static str>,
    files: Vec<MediaFile>,
    results: Vec<CompressionResult>,
    processing: bool,
    selected_preset: usize,
    browser_path: PathBuf,
    browser_entries: Vec<PathBuf>,
    browser_state: ListState,
    loading: bool,
    progress_current: usize,
    progress_total: usize,
    current_file: String,
}

impl App {
    fn new() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let mut app = Self {
            exit: false,
            screen: Screen::Main,
            input_mode: InputMode::Normal,
            input_path: String::new(),
            input_cursor: 0,
            quality: 80,
            format_index: 0,
            formats: vec!["webp", "avif", "jpeg", "png"],
            files: Vec::new(),
            results: Vec::new(),
            processing: false,
            selected_preset: 0,
            browser_path: home,
            browser_entries: Vec::new(),
            browser_state: ListState::default(),
            loading: false,
            progress_current: 0,
            progress_total: 0,
            current_file: String::new(),
        };
        app.load_browser_entries();
        app
    }

    fn load_browser_entries(&mut self) {
        self.browser_entries.clear();

        if let Some(parent) = self.browser_path.parent() {
            self.browser_entries.push(parent.to_path_buf());
        }

        if let Ok(entries) = fs::read_dir(&self.browser_path) {
            let mut dirs: Vec<_> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            dirs.sort();
            self.browser_entries.extend(dirs);
        }

        if self.browser_state.selected().is_none() && !self.browser_entries.is_empty() {
            self.browser_state.select(Some(0));
        }
    }

    fn browser_select(&mut self) {
        if let Some(idx) = self.browser_state.selected() {
            if let Some(path) = self.browser_entries.get(idx) {
                if idx == 0 && self.browser_path.parent().is_some() {
                    self.browser_path = path.clone();
                } else {
                    self.browser_path = path.clone();
                }
                self.load_browser_entries();
                self.browser_state.select(Some(0));
            }
        }
    }

    fn browser_confirm(&mut self) {
        self.input_path = self.browser_path.to_string_lossy().to_string();
        self.screen = Screen::Main;
    }

    fn apply_preset(&mut self) {
        let presets = CompressionPreset::all_presets();
        if let Some(preset) = presets.get(self.selected_preset) {
            self.quality = preset.quality;
            self.format_index = match preset.target_format.as_str() {
                "webp" => 0,
                "avif" => 1,
                "jpeg" => 2,
                "png" => 3,
                _ => 0,
            };
        }
    }

    fn parse_format(&self) -> TargetFormat {
        match self.formats.get(self.format_index) {
            Some(&"webp") => TargetFormat::WebP,
            Some(&"avif") => TargetFormat::AVIF,
            Some(&"jpeg") => TargetFormat::JPEG,
            Some(&"png") => TargetFormat::PNG,
            _ => TargetFormat::WebP,
        }
    }
}

fn main() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("Error: {err:?}");
    }

    Ok(())
}

fn run_app<B: ratatui::backend::Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()> {
    let files_shared = Arc::new(Mutex::new(Vec::new()));
    let loading_shared = Arc::new(Mutex::new(false));
    let processing_shared = Arc::new(Mutex::new(false));
    let progress_current_shared = Arc::new(Mutex::new(0_usize));
    let current_file_shared = Arc::new(Mutex::new(String::new()));
    let results_shared = Arc::new(Mutex::new(Vec::new()));

    loop {
        // Update app state from shared data
        if let Ok(loading) = loading_shared.try_lock() {
            if app.loading && !*loading {
                app.loading = false;
                if let Ok(files) = files_shared.try_lock() {
                    app.files = files.clone();
                }
            }
        }

        if let Ok(processing) = processing_shared.try_lock() {
            if app.processing && !*processing {
                app.processing = false;
                if let Ok(results) = results_shared.try_lock() {
                    app.results = results.clone();
                }
                app.screen = Screen::Main;
            }
        }

        if let Ok(current) = progress_current_shared.try_lock() {
            app.progress_current = *current;
        }

        if let Ok(file) = current_file_shared.try_lock() {
            app.current_file = file.clone();
        }

        terminal.draw(|f| ui(f, app))?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                handle_key_with_shared(
                    app,
                    key.code,
                    key.modifiers,
                    &files_shared,
                    &loading_shared,
                    &processing_shared,
                    &progress_current_shared,
                    &current_file_shared,
                    &results_shared,
                );
            }
        }

        if app.exit {
            break;
        }
    }
    Ok(())
}

fn handle_key_with_shared(
    app: &mut App,
    key: KeyCode,
    modifiers: KeyModifiers,
    files_shared: &Arc<Mutex<Vec<MediaFile>>>,
    loading_shared: &Arc<Mutex<bool>>,
    processing_shared: &Arc<Mutex<bool>>,
    progress_current_shared: &Arc<Mutex<usize>>,
    current_file_shared: &Arc<Mutex<String>>,
    results_shared: &Arc<Mutex<Vec<CompressionResult>>>,
) {
    match (&app.screen, &app.input_mode, key) {
        (_, _, KeyCode::Char('c')) if modifiers.contains(KeyModifiers::CONTROL) => {
            app.exit = true;
        }
        (Screen::Main, InputMode::Normal, KeyCode::Esc) => app.exit = true,
        (Screen::Main, InputMode::Normal, KeyCode::Char('q')) => app.exit = true,
        (Screen::Main, InputMode::Normal, KeyCode::Char('b')) => {
            app.screen = Screen::Browser;
        }
        (Screen::Main, InputMode::Normal, KeyCode::Char('s')) => app.screen = Screen::Settings,
        (Screen::Main, InputMode::Normal, KeyCode::Char('i')) => {
            app.input_mode = InputMode::Editing;
        }
        (Screen::Main, InputMode::Normal, KeyCode::Char('p')) => {
            let presets = CompressionPreset::all_presets();
            app.selected_preset = (app.selected_preset + 1) % presets.len();
            app.apply_preset();
        }
        (Screen::Main, InputMode::Normal, KeyCode::Enter) => {
            if !app.input_path.is_empty() && !app.loading {
                start_scan_async(app, files_shared, loading_shared);
            }
        }
        (Screen::Main, InputMode::Editing, KeyCode::Char(c)) => {
            app.input_path.insert(app.input_cursor, c);
            app.input_cursor += 1;
        }
        (Screen::Main, InputMode::Editing, KeyCode::Backspace) => {
            if app.input_cursor > 0 {
                app.input_cursor -= 1;
                app.input_path.remove(app.input_cursor);
            }
        }
        (Screen::Main, InputMode::Editing, KeyCode::Left) => {
            app.input_cursor = app.input_cursor.saturating_sub(1);
        }
        (Screen::Main, InputMode::Editing, KeyCode::Right) => {
            if app.input_cursor < app.input_path.len() {
                app.input_cursor += 1;
            }
        }
        (Screen::Main, InputMode::Editing, KeyCode::Esc) => {
            app.input_mode = InputMode::Normal;
        }
        (Screen::Main, InputMode::Editing, KeyCode::Enter) => {
            app.input_mode = InputMode::Normal;
            if !app.input_path.is_empty() && !app.loading {
                start_scan_async(app, files_shared, loading_shared);
            }
        }
        (Screen::Main, InputMode::Normal, KeyCode::Char('c'))
            if !app.files.is_empty() && !app.processing =>
        {
            start_compression_async(
                app,
                processing_shared,
                progress_current_shared,
                current_file_shared,
                results_shared,
            );
        }
        (Screen::Browser, _, KeyCode::Esc) => app.screen = Screen::Main,
        (Screen::Browser, _, KeyCode::Up) => {
            let i = app.browser_state.selected().unwrap_or(0);
            if i > 0 {
                app.browser_state.select(Some(i - 1));
            }
        }
        (Screen::Browser, _, KeyCode::Down) => {
            let i = app.browser_state.selected().unwrap_or(0);
            if i < app.browser_entries.len().saturating_sub(1) {
                app.browser_state.select(Some(i + 1));
            }
        }
        (Screen::Browser, _, KeyCode::Enter) => {
            app.browser_select();
        }
        (Screen::Browser, _, KeyCode::Char(' ')) => {
            app.input_path = app.browser_path.to_string_lossy().to_string();
            app.screen = Screen::Main;
            if !app.loading {
                start_scan_async(app, files_shared, loading_shared);
            }
        }
        (Screen::Settings, _, KeyCode::Esc) => app.screen = Screen::Main,
        (Screen::Settings, _, KeyCode::Up) => {
            app.quality = (app.quality + 5).min(100);
        }
        (Screen::Settings, _, KeyCode::Down) => {
            app.quality = app.quality.saturating_sub(5).max(10);
        }
        (Screen::Settings, _, KeyCode::Left) => {
            app.format_index = app.format_index.saturating_sub(1);
        }
        (Screen::Settings, _, KeyCode::Right) => {
            app.format_index = (app.format_index + 1).min(app.formats.len() - 1);
        }
        _ => {}
    }
}

fn start_scan_async(
    app: &mut App,
    files_shared: &Arc<Mutex<Vec<MediaFile>>>,
    loading_shared: &Arc<Mutex<bool>>,
) {
    app.loading = true;
    app.files.clear();
    app.current_file = "Scanning...".to_string();
    *loading_shared.lock().unwrap() = true;

    let path = app.input_path.clone();
    let files_clone = Arc::clone(files_shared);
    let loading_clone = Arc::clone(loading_shared);

    thread::spawn(move || {
        let handler = FileHandler::new();
        if let Ok(scanned) = handler.scan_directory(&path) {
            *files_clone.lock().unwrap() = scanned;
        }
        *loading_clone.lock().unwrap() = false;
    });
}

fn start_compression_async(
    app: &mut App,
    processing_shared: &Arc<Mutex<bool>>,
    progress_current_shared: &Arc<Mutex<usize>>,
    current_file_shared: &Arc<Mutex<String>>,
    results_shared: &Arc<Mutex<Vec<CompressionResult>>>,
) {
    app.processing = true;
    app.progress_current = 0;
    app.progress_total = app.files.len();
    app.current_file.clear();
    app.results.clear();
    app.screen = Screen::Processing;
    *processing_shared.lock().unwrap() = true;

    let files = app.files.clone();
    let settings = CompressionSettings {
        quality: app.quality,
        target_format: app.parse_format(),
        overwrite_original: false,
        create_backup: false,
        output_folder: None,
        adaptive_compression: true,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        use_parallel: false,
        keep_in_subfolder: true,
    };

    let results_clone = Arc::clone(results_shared);
    let progress_clone = Arc::clone(progress_current_shared);
    let file_clone = Arc::clone(current_file_shared);
    let processing_clone = Arc::clone(processing_shared);

    thread::spawn(move || {
        let engine = CompressionEngine::new();

        for (idx, file) in files.iter().enumerate() {
            *file_clone.lock().unwrap() = file.filename.clone();

            if let Ok(batch_results) = engine.compress_batch(vec![file.clone()], &settings) {
                if let Some(result) = batch_results.into_iter().next() {
                    results_clone.lock().unwrap().push(result);
                }
            }

            *progress_clone.lock().unwrap() = idx + 1;
        }

        *processing_clone.lock().unwrap() = false;
    });
}

fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(f.size());

    render_header(f, chunks[0]);

    match app.screen {
        Screen::Main => render_main(f, chunks[1], app),
        Screen::Browser => render_browser(f, chunks[1], app),
        Screen::Settings => render_settings(f, chunks[1], app),
        Screen::Processing => render_processing(f, chunks[1], app),
    }

    render_footer(f, chunks[2], app);
}

fn render_header(f: &mut Frame, area: Rect) {
    let title = Paragraph::new("🗜️  RCompress TUI - Media Compression Tool")
        .style(
            Style::default()
                .fg(Color::Rgb(100, 200, 255))
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .border_type(ratatui::widgets::BorderType::Rounded),
        );
    f.render_widget(title, area);
}

fn render_main(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Min(0),
            Constraint::Length(8),
        ])
        .split(area);

    // Input section
    let input_style = match app.input_mode {
        InputMode::Editing => Style::default().fg(Color::Yellow),
        InputMode::Normal => Style::default().fg(Color::White),
    };

    let input_text = vec![
        Line::from(vec![
            Span::raw("Path: "),
            Span::styled(&app.input_path, input_style),
        ]),
        Line::from(""),
        Line::from(match app.input_mode {
            InputMode::Editing => "⌨️  Type path, ESC to cancel, Enter to scan",
            InputMode::Normal => "💡 Press 'i' to edit, 'b' to browse, Enter to scan",
        }),
    ];
    let input_block = Paragraph::new(input_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(match app.input_mode {
                InputMode::Editing => Style::default().fg(Color::Yellow),
                InputMode::Normal => Style::default().fg(Color::White),
            })
            .title(match app.input_mode {
                InputMode::Editing => "📝 Input (EDITING)",
                InputMode::Normal => "📁 Input",
            }),
    );
    f.render_widget(input_block, chunks[0]);

    // Show cursor when editing
    if matches!(app.input_mode, InputMode::Editing) {
        f.set_cursor(chunks[0].x + app.input_cursor as u16 + 7, chunks[0].y + 1);
    }

    // Files list
    if app.loading {
        let placeholder = Paragraph::new("🔄 Loading files...")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Yellow))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(ratatui::widgets::BorderType::Rounded)
                    .border_style(Style::default().fg(Color::Yellow))
                    .title("📦 Files"),
            );
        f.render_widget(placeholder, chunks[1]);
    } else if !app.files.is_empty() {
        let items: Vec<ListItem> = app
            .files
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let size = CompressionResult::format_size(f.size_bytes);
                let icon = match f.file_type {
                    FileType::Image(_) => "🖼️ ",
                    FileType::Video(_) => "🎬 ",
                };
                ListItem::new(format!("{}{}. {} ({})", icon, i + 1, f.filename, size))
                    .style(Style::default().fg(Color::Cyan))
            })
            .collect();

        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(Color::Green))
                .title(format!("📦 Files ({} found)", app.files.len())),
        );
        f.render_widget(list, chunks[1]);
    } else {
        let placeholder = Paragraph::new(
            "🔍 No files scanned yet\n\nPress 'b' to browse folders or 'i' to type a path",
        )
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .title("📦 Files"),
        );
        f.render_widget(placeholder, chunks[1]);
    }

    // Preset info
    let presets = CompressionPreset::all_presets();
    let preset = &presets[app.selected_preset];
    let preset_text = vec![
        Line::from(vec![
            Span::raw("🎯 Preset: "),
            Span::styled(
                &preset.name,
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(format!("⚙️  Quality: {}%", preset.quality)),
        Line::from(format!("📄 Format: {}", preset.target_format)),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "b",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" browse | "),
            Span::styled(
                "p",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" presets | "),
            Span::styled(
                "s",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" settings | "),
            Span::styled(
                "c",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" compress"),
        ]),
    ];
    let preset_block = Paragraph::new(preset_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(Color::Magenta))
            .title("⚙️  Current Settings"),
    );
    f.render_widget(preset_block, chunks[2]);
}

fn render_browser(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let path_display = Paragraph::new(app.browser_path.to_string_lossy().to_string())
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .title("📂 Current Path"),
        );
    f.render_widget(path_display, chunks[0]);

    let items: Vec<ListItem> = app
        .browser_entries
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let name = if i == 0 && app.browser_path.parent().is_some() {
                "📁 ..".to_string()
            } else {
                format!(
                    "📁 {}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                )
            };
            ListItem::new(name).style(Style::default().fg(Color::White))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(Color::Green))
                .title("📂 Directories (↑↓ navigate, Enter open, Space select, ESC back)"),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    f.render_stateful_widget(list, chunks[1], &mut app.browser_state.clone());
}

fn render_settings(f: &mut Frame, area: Rect, app: &App) {
    let text = vec![
        Line::from(vec![Span::styled(
            "⚙️  Settings Configuration",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::raw("📊 Quality: "),
            Span::styled(
                format!("{}%", app.quality),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::styled("(↑/↓ to adjust)", Style::default().fg(Color::DarkGray)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("📄 Format: "),
            Span::styled(
                app.formats[app.format_index],
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::styled("(←/→ to change)", Style::default().fg(Color::DarkGray)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "ESC",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" to return to main screen"),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(Color::Cyan))
                .title("⚙️  Settings"),
        )
        .alignment(Alignment::Left);
    f.render_widget(paragraph, area);
}

fn render_processing(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(0)])
        .split(area);

    #[allow(clippy::cast_precision_loss)]
    let progress = if app.progress_total == 0 {
        0.0
    } else {
        app.progress_current as f64 / app.progress_total as f64
    };

    let gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(Color::Green))
                .title("⏳ Progress"),
        )
        .gauge_style(
            Style::default()
                .fg(Color::Green)
                .bg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .label(format!(
            "{}/{} files",
            app.progress_current, app.progress_total
        ))
        .ratio(progress);

    f.render_widget(gauge, chunks[0]);

    let current_text = if app.current_file.is_empty() {
        "Preparing...".to_string()
    } else {
        format!("Processing: {}", app.current_file)
    };

    let info = Paragraph::new(current_text)
        .style(Style::default().fg(Color::Cyan))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .title("📄 Current File"),
        );

    f.render_widget(info, chunks[1]);
}

fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    let help_text = match (&app.screen, &app.input_mode) {
        (Screen::Main, InputMode::Normal) => vec![
            Span::styled(
                "ESC/q",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Quit | "),
            Span::styled(
                "Ctrl+C",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Force Exit | "),
            Span::styled(
                "b",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Browse | "),
            Span::styled(
                "i",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Edit | "),
            Span::styled(
                "s",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Settings | "),
            Span::styled(
                "p",
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Presets | "),
            Span::styled(
                "c",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Compress"),
        ],
        (Screen::Main, InputMode::Editing) => vec![
            Span::styled(
                "ESC",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Cancel | "),
            Span::styled(
                "Enter",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Confirm | "),
            Span::styled("⌨️  Type to edit path", Style::default().fg(Color::Yellow)),
        ],
        (Screen::Browser, _) => vec![
            Span::styled(
                "ESC",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Back | "),
            Span::styled(
                "↑↓",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Navigate | "),
            Span::styled(
                "Enter",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Open | "),
            Span::styled(
                "Space",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Select & Scan"),
        ],
        (Screen::Settings, _) => vec![
            Span::styled(
                "ESC",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Back | "),
            Span::styled(
                "↑↓",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Quality | "),
            Span::styled(
                "←→",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Format"),
        ],
        (Screen::Processing, _) => vec![Span::styled(
            "⏳ Processing files...",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )],
    };

    let footer = Paragraph::new(Line::from(help_text))
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(Color::DarkGray)),
        );
    f.render_widget(footer, area);
}
