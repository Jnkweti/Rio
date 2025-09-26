use std::error::Error;
use rusty_audio::Audio;

fn main() -> Result <(), Box<dyn Error>> {
    let mut audio = Audio::new();
    audio.add("explosion", "explosion.mp3");
    audio.add("move", "move.mp3");
    audio.add("start", "start.mp3");
    audio.add("won", "won.mp3");
    audio.add("lost", "lost.mp3");
    audio.add("shoot", "shoot.mp3");

    audio.play("start");

    audio.wait();
    Ok(())
}
