use std::{io, time::Duration};

use crate::event::Event;

use super::EventSource;

#[derive(Debug, Default)]
pub struct WasiEventSource;

impl WasiEventSource {
    pub(crate) fn new() -> Self {
        Self
    }
}

#[derive(Debug, Clone, Default)]
pub struct WasiWaker;

impl WasiWaker {
    pub fn wake(&self) -> io::Result<()> {
        Ok(())
    }
}

impl EventSource for WasiEventSource {
    fn try_read(&mut self, _timeout: Option<Duration>) -> io::Result<Option<Event>> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "event source is not implemented on wasi",
        ))
    }

    fn waker(&self) -> WasiWaker {
        WasiWaker
    }
}
