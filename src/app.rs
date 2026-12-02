use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, LineGauge, Paragraph, canvas},
};

pub struct App {
    pub quitting: bool,
    health: u16,
    xp: u16,
    next_level_xp: u16,
}

impl App {
    pub fn render(&self, frame: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Min(0),
            ])
            .split(frame.area());

        let hp_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(3), Constraint::Min(0)])
            .split(chunks[0]);

        frame.render_widget(
            Paragraph::new("HP ")
                .alignment(Alignment::Left)
                .style(Style::default().fg(Color::Red).bg(Color::Black)),
            hp_chunks[0],
        );

        let hp_gauge = LineGauge::default()
            .filled_style(Style::default().fg(Color::Red).bg(Color::Black))
            .ratio(self.health as f64 / 1000.0);

        frame.render_widget(hp_gauge, hp_chunks[1]);

        let hp_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(3), Constraint::Min(0)])
            .split(chunks[0]);

        frame.render_widget(
            Paragraph::new("HP ")
                .alignment(Alignment::Left)
                .style(Style::default().fg(Color::Red).bg(Color::Black)),
            hp_chunks[0],
        );

        let hp_gauge = LineGauge::default()
			.label("")
            .filled_style(Style::default().fg(Color::Red).bg(Color::Black))
            .ratio(self.health as f64 / 1000.0);

        frame.render_widget(hp_gauge, hp_chunks[1]);

        let xp_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(3), Constraint::Min(0)])
            .split(chunks[1]);

        frame.render_widget(
            Paragraph::new("XP ")
                .alignment(Alignment::Left)
                .style(Style::default().fg(Color::LightBlue).bg(Color::Black)),
            xp_chunks[0],
        );

        let xp_gauge = LineGauge::default()
			.label("")
            .filled_style(Style::default().fg(Color::LightBlue).bg(Color::Black))
            .ratio(self.xp as f64 / self.next_level_xp as f64);

        frame.render_widget(xp_gauge, xp_chunks[1]);

        let main_canvas = canvas::Canvas::default()
            .block(Block::default())
            .paint(|ctx| {});
        frame.render_widget(main_canvas, chunks[2]);
    }

    pub fn quit(&mut self) {
        self.quitting = true;
    }

    pub fn damage(&mut self, amount: u16) {
        self.health = self.health.saturating_sub(amount);
        if self.health == 0 {
            todo!("Handle player death");
        }
    }

    pub fn heal(&mut self, amount: u16) {
        self.health = self.health.saturating_add(amount).min(1000);
    }

    pub fn gain_experience(&mut self, amount: u16) {
        self.xp = self.xp.saturating_add(amount);
        if self.xp >= self.next_level_xp {
            self.level_up();
        }
    }

    fn level_up(&mut self) {
        todo!("Handle level up");
    }
}

impl Default for App {
    fn default() -> App {
        App {
            quitting: false,
            health: 1000,
            xp: 0,
            next_level_xp: 100,
        }
    }
}
