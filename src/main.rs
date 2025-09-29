use std::error::Error;
use crossterm::cursor::{Hide, Show};
use rusty_audio::Audio;
use std::io;
use crossterm::{terminal, ExecutableCommand};
use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen};

fn main() -> Result <(), Box<dyn Error>> {
    let mut audio = Audio::new();
    audio.add("explosion", "explosion.mp3");
    audio.add("move", "move.mp3");
    audio.add("start", "start.mp3");
    audio.add("won", "won.mp3");
    audio.add("lost", "lost.mp3");
    audio.add("shoot", "shoot.mp3");

    let mut stdout =io::stdout();
    terminal::enable_raw_mode()?;
    stdout.execute(EnterAlternateScreen)?;
    stdout.execute(Hide)?;

    'gameloop:loop{
        while event::poll(Duration::default())?
        {
            if let Event::Key(key_event) = event::read()?{
                match key_event.code{
                    KeyCode::Esc | KeyCode::Char('q') => {
                        audio.play("lose");
                        break 'gameloop;
                    }
                    _ => {}
                }
            }
        }
    }

    audio.wait();
    stdout.execute(Show)?;
    stdout.execute(LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    Ok(())
}
