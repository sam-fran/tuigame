use ratatui::{
	Frame,
	layout::{Constraint, Direction, Alignment, Layout},
	style::{Color, Style},
	symbols::border,
	widgets::{Block, Borders, LineGauge, Paragraph, canvas},
};

pub struct App {
	pub quitting: bool,
	health: u16,
	scene: GameScene,
}

enum GameScene {
	MainGame,
	DeathScreen,
}

const YOU_DIED: &str = concat!(
r" __ __            ____  _       _   ", "\n",
r"|  |  |___ _ _   |    \|_|___ _| |  ", "\n",
r"|_   _| . | | |  |  |  | | -_| . |_ ", "\n",
r"  |_| |___|___|  |____/|_|___|___|_|", "\n",
);

impl App {
	pub fn render(&self, frame: &mut Frame) {
		match self.scene {
			GameScene::MainGame => {
				let chunks = Layout::default()
					.direction(Direction::Vertical)
					.constraints([
						Constraint::Length(2), // Top bar
						Constraint::Min(0),    // Main game canvas
					])
					.split(frame.area());

				let top_bar = Layout::default()
					.direction(Direction::Horizontal)
					.constraints([Constraint::Length(12), Constraint::Min(0)])
					.split(chunks[0]);

				let title_bar = Paragraph::new("Title TBD")
					.style(Style::new().fg(Color::Blue))
					.centered()
					.block(
						Block::new()
							.borders(Borders::BOTTOM | Borders::RIGHT)
							.border_set(border::ROUNDED),
					);
				frame.render_widget(title_bar, top_bar[0]);

				let hp_gauge = LineGauge::default()
					.label("")
					.filled_symbol("█")
					.filled_style(Style::default().fg(Color::Red).bg(Color::Black))
					.unfilled_symbol(" ")
					.ratio(self.health as f64 / 1000.0);
				frame.render_widget(hp_gauge, top_bar[1]);

				let game_canvas = canvas::Canvas::default()
					.block(Block::default())
					.paint(|ctx| {});
				frame.render_widget(game_canvas, chunks[1]);
			}
			GameScene::DeathScreen => {
				let paragraph = Paragraph::new(YOU_DIED)
					.alignment(Alignment::Center)
					.style(Style::default().fg(Color::LightRed));

				let vertical = Layout::default()
					.direction(Direction::Vertical)
					.constraints([
						Constraint::Fill(1),
						Constraint::Length(4),
						Constraint::Fill(1),
					])
					.split(frame.area());

				frame.render_widget(paragraph, vertical[1]);
			}
		}
	}

	pub fn damage(&mut self, amount: u16) {
		self.health = self.health.saturating_sub(amount);
		if self.health == 0 {
			self.scene = GameScene::DeathScreen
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
			scene: GameScene::MainGame,
		}
	}
}
