use std::io::{self, BufWriter, Stdout};

use crate::{event::source::WasiEventSource, Event, EventReader, WindowSize};

use super::Terminal;

const BUF_SIZE: usize = 4096;

#[derive(Debug)]
pub struct WasiTerminal {
    reader: EventReader,
    write: BufWriter<Stdout>,
}

impl WasiTerminal {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            reader: EventReader::new(WasiEventSource::new()),
            write: BufWriter::with_capacity(BUF_SIZE, io::stdout()),
        })
    }

    fn dimensions_from_env() -> WindowSize {
        let rows = std::env::var("LINES")
            .ok()
            .and_then(|value| value.parse::<u16>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(24);
        let cols = std::env::var("COLUMNS")
            .ok()
            .and_then(|value| value.parse::<u16>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(80);

        WindowSize {
            cols,
            rows,
            pixel_width: None,
            pixel_height: None,
        }
    }
}

impl io::Write for WasiTerminal {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.write.flush()
    }
}

impl Terminal for WasiTerminal {
    fn enter_raw_mode(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn enter_cooked_mode(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn get_dimensions(&self) -> io::Result<WindowSize> {
        Ok(Self::dimensions_from_env())
    }

    fn event_reader(&self) -> EventReader {
        self.reader.clone()
    }

    fn poll<F: Fn(&Event) -> bool>(
        &self,
        _filter: F,
        _timeout: Option<std::time::Duration>,
    ) -> io::Result<bool> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "terminal polling is not implemented on wasi",
        ))
    }

    fn read<F: Fn(&Event) -> bool>(&self, _filter: F) -> io::Result<Event> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "terminal reads are not implemented on wasi",
        ))
    }

    fn set_panic_hook(&mut self, _f: impl Fn(&mut WasiTerminal) + Send + Sync + 'static) {}
}
