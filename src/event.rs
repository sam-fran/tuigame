use color_eyre::Result;
use crossterm::event::{
	self,
	Event::{self},
	KeyCode, KeyEventKind, ModifierKeyCode,
};

use crate::app::App;

pub fn handle_events(app: &mut App) -> Result<()> {
	if let Event::Key(key) = event::read()? {
		if key.kind != KeyEventKind::Press {
			return Ok(());
		}

		match key.code {
			KeyCode::Modifier(ModifierKeyCode::RightControl) | KeyCode::Char('c') => {
				app.quitting = true;
			}

			KeyCode::Char('q') | KeyCode::Esc => {
				app.quitting = true;
			}

			KeyCode::Up | KeyCode::Char('w') => app.up(),
			KeyCode::Down | KeyCode::Char('s') => app.down(),
			KeyCode::Left | KeyCode::Char('a') => app.left(),
			KeyCode::Right | KeyCode::Char('d') => app.right(),

			// REMEMBER TO REMOVE THESE
			KeyCode::Char('h') => app.heal(200),
			KeyCode::Char('g') => app.damage(300),

			_ => {}
		}
	}

	Ok(())
}
