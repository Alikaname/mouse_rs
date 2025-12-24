use enigo::{Button, Direction::Click, Enigo, Mouse, Settings};
use std::thread;
use std::time::Duration;

fn main() {
    let wait_time = Duration::from_secs(60);
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    loop {
        thread::sleep(wait_time);
        enigo.button(Button::Left, Click).unwrap();
    }
}
