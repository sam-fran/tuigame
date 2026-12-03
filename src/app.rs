use ratatui::{
	Frame,
	layout::{Alignment, Constraint, Direction, Layout},
	style::{Color, Style},
	widgets::{Block, LineGauge, Paragraph, canvas},
};

pub struct App {
	pub quitting: bool,
	health: u16,
}

impl App {
	pub fn render(&self, frame: &mut Frame) {
		let main_chunks = Layout::default()
			.direction(Direction::Vertical)
			.constraints([
				Constraint::Length(1), // HP bar
				Constraint::Length(1), // XP bar
				Constraint::Min(0),    // Main game canvas
			])
			.split(frame.area());

		let hp_chunks = Layout::default()
			.direction(Direction::Horizontal)
			.constraints([
				Constraint::Length(2), // "HP" label
				Constraint::Min(0),    // Actual bar
			])
			.split(main_chunks[0]);

		frame.render_widget(
			Paragraph::new("HP")
				.alignment(Alignment::Left)
				.style(Style::default().fg(Color::Red).bg(Color::Black)),
			hp_chunks[0],
		);

		let hp_gauge = LineGauge::default()
			.label("")
			.filled_symbol("█")
			.filled_style(Style::default().fg(Color::Red).bg(Color::Black))
			.ratio(self.health as f64 / 1000.0);

		frame.render_widget(hp_gauge, hp_chunks[1]);

		let main_canvas = canvas::Canvas::default()
			.block(Block::default())
			.paint(|ctx| {});
		frame.render_widget(main_canvas, main_chunks[2]);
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

	pub fn up(&mut self) {}

	pub fn down(&mut self) {}

	pub fn left(&mut self) {}

	pub fn right(&mut self) {}
}

impl Default for App {
	fn default() -> App {
		App {
			quitting: false,
			health: 1000,
		}
	}
}
