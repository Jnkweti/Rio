use std::error::Error;
use std::sync::mpsc;
use crossterm::cursor::{Hide, Show};
use crossterm::event::Event;
use rusty_audio::Audio;
use rust::frame::new_frame;
use rust::{frame, render};
use std::{io, thread};
use crossterm::{event, terminal, ExecutableCommand};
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

    // Render loop
    let (render_tx, render_rx) = mpsc::channel();
    let render_handle = thread::spawn(move || {
        let mut last_frame = frame::new_frame();
        let mut stdout = io::stdout();
        render::render(&mut stdout, &last_frame, &last_frame, true);
        loop{
            match render_rx.recv(){
                Ok(x) => x,
                Err(_) => break,
            };
            render::render(&mut stdout, &last_frame, &curr_frame, false);
            last_frame = curr_frame;
        }
    });

    'gameloop:loop{
        //init per frame
        let curr_frame = new_frame();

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
        let _ = render_tx.send(curr_frame);
        thread::sleep(Duration::from_millis(1));
    }

    drop(render_tx);
    render_handle.join().unwrap();

    audio.wait();
    stdout.execute(Show)?;
    stdout.execute(LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    Ok(())
}
