mod app;
mod event;

use color_eyre::Result;
use ratatui::DefaultTerminal;

use app::App;

fn main() -> Result<()> {
    color_eyre::install()?;

    ratatui::run(run)
}

fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    let mut app = App::default();

	app.gain_experience(50);

    while !app.quitting {
        terminal.draw(|frame| app.render(frame))?;
        event::handle_events(&mut app)?;
    }

    Ok(())
}
