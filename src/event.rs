use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};

use crate::app::App;

pub fn handle_events(app: &mut App) -> Result<()> {
    if let Event::Key(key) = event::read()? {
        // Avoid handling key release events.
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                app.quit();
            }

            KeyCode::Up => {
                app.damage(100);
            }

            _ => {}
        }
    }

    Ok(())
}
