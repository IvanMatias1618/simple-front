mod parser;
mod builder;
mod launcher;
mod builder3;
mod builder_appimage;
mod ricer;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph, Tabs, Wrap},
    Terminal,
};
use std::io;
use crate::builder::Game;

struct App {
    platforms: Vec<String>,
    platform_index: usize,
    games: Vec<Game>,
    game_index: usize,
    columns: usize,
}

impl App {
    fn new(config: &crate::parser::Config) -> App {
        let mut platforms = Vec::new();
        let mut all_games = Vec::new();

        for platform in &config.platforms {
            platforms.push(platform.name.clone());
            match platform.name.to_lowercase().as_str() {
                "rpcs3" => all_games.extend(builder3::build_rpcs3_catalog(platform)),
                "my-appimage" => all_games.extend(builder_appimage::build_appimage_catalog(platform)),
                _ => all_games.extend(builder::build_catalog(&crate::parser::Config {
                    platforms: vec![platform.clone()],
                })),
            }
        }

        App {
            platforms,
            platform_index: 0,
            games: all_games,
            game_index: 0,
            columns: 3,
        }
    }

    fn current_games(&self) -> Vec<&Game> {
        if self.platforms.is_empty() { return vec![]; }
        let platform = &self.platforms[self.platform_index];
        self.games.iter().filter(|g| g.platform == *platform).collect()
    }

    fn next_platform(&mut self) {
        if !self.platforms.is_empty() {
            self.platform_index = (self.platform_index + 1) % self.platforms.len();
            self.game_index = 0;
        }
    }

    fn prev_platform(&mut self) {
        if !self.platforms.is_empty() {
            if self.platform_index > 0 {
                self.platform_index -= 1;
            } else {
                self.platform_index = self.platforms.len() - 1;
            }
            self.game_index = 0;
        }
    }

    fn move_up(&mut self) {
        if self.game_index >= self.columns {
            self.game_index -= self.columns;
        }
    }

    fn move_down(&mut self) {
        let len = self.current_games().len();
        if self.game_index + self.columns < len {
            self.game_index += self.columns;
        }
    }

    fn move_left(&mut self) {
        if self.game_index > 0 {
            self.game_index -= 1;
        }
    }

    fn move_right(&mut self) {
        let len = self.current_games().len();
        if self.game_index + 1 < len {
            self.game_index += 1;
        }
    }
}

fn main() -> Result<(), io::Error> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let config = parser::load_config("src/config.toml");
    let app = App::new(&config);

    let res = run_app(&mut terminal, app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, mut app: App) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, &app)).map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => return Ok(()),
                KeyCode::Char('l') => app.next_platform(),
                KeyCode::Char('h') => app.prev_platform(),
                KeyCode::Char(',') => app.move_up(),
                KeyCode::Char('o') => app.move_down(),
                KeyCode::Char('a') => app.move_left(),
                KeyCode::Char('e') => app.move_right(),
                KeyCode::Char('r') => {
                    ricer::run_rice(&app.games);
                }
                KeyCode::Enter => {
                    let current = app.current_games();
                    if let Some(game) = current.get(app.game_index) {
                        let params: Vec<&str> = game.params.iter().map(|s| s.as_str()).collect();
                        launcher::launch_game(&game.emulator, &params, &game.rom_path);
                    }
                }
                _ => {}
            }
        }
    }
}

fn ui(f: &mut ratatui::Frame, app: &App) {
    let size = f.area();

    // MAIN LAYOUT (Header 10%, Body 85%, Footer 5%)
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(85),
            Constraint::Percentage(5),
        ])
        .split(size);

    // HEADER: Platform Menu
    let titles: Vec<Line> = app.platforms.iter().map(|p| Line::from(p.as_str())).collect();
    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL).title("Plataformas"))
        .select(app.platform_index)
        .highlight_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD));
    f.render_widget(tabs, main_chunks[0]);

    // BODY LAYOUT (Left 5/8, Right 3/8)
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(62), // ~5/8
            Constraint::Percentage(38), // ~3/8
        ])
        .split(main_chunks[1]);

    // LEFT: Game Grid
    let current_games = app.current_games();
    let grid_block = Block::default().borders(Borders::ALL).title("Juegos");
    f.render_widget(grid_block, body_chunks[0]);
    
    // Render grid items
    let inner_grid = body_chunks[0].inner(ratatui::layout::Margin { horizontal: 1, vertical: 1 });
    let rows = (current_games.len() as f32 / app.columns as f32).ceil() as usize;
    
    if !current_games.is_empty() {
        let row_constraints = vec![Constraint::Length(4); rows];
        let grid_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(row_constraints)
            .split(inner_grid);

        for (i, game) in current_games.iter().enumerate() {
            let row = i / app.columns;
            let col = i % app.columns;
            
            let col_layout = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(33),
                    Constraint::Percentage(33),
                    Constraint::Percentage(33),
                ])
                .split(grid_layout[row]);

            let mut style = Style::default();
            if i == app.game_index {
                style = style.fg(Color::Cyan).add_modifier(Modifier::BOLD);
            }

            let item = Paragraph::new(game.title.as_str())
                .block(Block::default().borders(Borders::ALL))
                .style(style);
            f.render_widget(item, col_layout[col]);
        }
    }

    // RIGHT: Info (Image 3/8 Top, Desc 5/8 Bottom)
    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(37), // ~3/8
            Constraint::Percentage(63), // ~5/8
        ])
        .split(body_chunks[1]);

    // Right Top: Image Placeholder (Horizontal)
    let img_block = Block::default().borders(Borders::ALL).title("Imagen");
    let img_placeholder = Paragraph::new("\n\n[ IMAGEN HORIZONTAL ]\n   colores.jpeg")
        .alignment(ratatui::layout::Alignment::Center)
        .block(img_block);
    f.render_widget(img_placeholder, right_chunks[0]);

    // Right Bottom: Description
    let desc_text = if let Some(game) = current_games.get(app.game_index) {
        game.description.as_str()
    } else {
        "Seleccione un juego"
    };
    let desc_block = Block::default().borders(Borders::ALL).title("Descripción");
    let desc_para = Paragraph::new(desc_text)
        .block(desc_block)
        .wrap(Wrap { trim: true });
    f.render_widget(desc_para, right_chunks[1]);

    // FOOTER: Shortcuts
    let footer_text = " [h/l] Plataforma  |  [,aoe] Navegar  |  [r] Rice  |  [Enter] Jugar  |  [q] Salir";
    let footer = Paragraph::new(footer_text)
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, main_chunks[2]);
}
