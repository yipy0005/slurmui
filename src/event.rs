use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event as CrosstermEvent, KeyEvent, MouseEvent};

/// All events the app can receive.
#[derive(Debug)]
pub enum Event {
    /// A keyboard event.
    Key(KeyEvent),
    /// A mouse event.
    Mouse(MouseEvent),
    /// Terminal was resized.
    Resize(u16, u16),
    /// Periodic tick to drive background refreshes.
    Tick,
}

/// Poll for the next event, blocking at most `tick_ms` milliseconds.
/// If no input arrives, returns `Event::Tick`.
pub fn next(tick_ms: u64) -> Result<Event> {
    if event::poll(Duration::from_millis(tick_ms))? {
        match event::read()? {
            CrosstermEvent::Key(k) => return Ok(Event::Key(k)),
            CrosstermEvent::Mouse(m) => return Ok(Event::Mouse(m)),
            CrosstermEvent::Resize(w, h) => return Ok(Event::Resize(w, h)),
            _ => {}
        }
    }
    Ok(Event::Tick)
}
