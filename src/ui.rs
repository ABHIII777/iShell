use ratatui::{
    backend::CrosstermBackend,
    Terminal,
    widgets::{Block, Borders, Paragraph, Wrap},
    layout::{Layout, Constraint, Direction},
    text::{Text, Line, Span},
};
use ratatui::crossterm::{
    execute,
    terminal,
};

// ⭐ Correct import
use strip_ansi_escapes::strip;

pub struct Tui {
    pub terminal: Terminal<CrosstermBackend<std::io::Stdout>>,
    pub scroll: u16,
}

impl Tui {
    pub fn new() -> Self {
        let mut stdout = std::io::stdout();
        execute!(stdout, terminal::EnterAlternateScreen).unwrap();
        terminal::enable_raw_mode().unwrap();

        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend).unwrap();

        Self {
            terminal,
            scroll: 0,
        }
    }

    pub fn draw(&mut self, output: &str, input: &str) {
        self.terminal
            .draw(|f| {
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Min(5),
                        Constraint::Length(3),
                    ])
                    .split(f.area());

                // Count output lines
                let total_lines = output.lines().count() as u16;

                // Visible height inside the bordered box
                let visible_height = chunks[0].height.saturating_sub(2);

                // Clamp scroll to avoid overscroll
                let max_scroll = total_lines.saturating_sub(visible_height);
                if self.scroll > max_scroll {
                    self.scroll = max_scroll;
                }

                let text = Text::from(
                    output
                        .lines()
                        .map(|line| Line::from(Span::raw(line)))
                        .collect::<Vec<_>>()
                );

                let output_widget = Paragraph::new(text)
                    .block(Block::default().borders(Borders::ALL).title("Output"))
                    .wrap(Wrap { trim: false })
                    .scroll((self.scroll, 0));

                let input_widget = Paragraph::new(input)
                    .block(Block::default().borders(Borders::ALL).title("Input"));

                f.render_widget(output_widget, chunks[0]);
                f.render_widget(input_widget, chunks[1]);
            })
            .unwrap();
    }


    pub fn cleanup(&mut self) {
        terminal::disable_raw_mode().unwrap();
        execute!(
            self.terminal.backend_mut(),
            terminal::LeaveAlternateScreen
        )
        .unwrap();
    }
}
