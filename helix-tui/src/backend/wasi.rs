use std::io::{self, BufWriter, Stdout, Write as _};

use helix_view::{
    graphics::{CursorKind, Rect, UnderlineStyle},
    theme::{self, Color, Modifier},
};
use termina::{
    escape::{
        csi::{self, Csi, SgrAttributes, SgrModifiers},
        osc::{self, Osc},
    },
    style::{CursorStyle, RgbColor},
    OneBased,
};

use crate::{buffer::Cell, terminal::Config};

use super::Backend;

macro_rules! decset {
    ($mode:ident) => {
        Csi::Mode(csi::Mode::SetDecPrivateMode(csi::DecPrivateMode::Code(
            csi::DecPrivateModeCode::$mode,
        )))
    };
}

macro_rules! decreset {
    ($mode:ident) => {
        Csi::Mode(csi::Mode::ResetDecPrivateMode(csi::DecPrivateMode::Code(
            csi::DecPrivateModeCode::$mode,
        )))
    };
}

const BUF_SIZE: usize = 4096;

#[derive(Debug)]
pub struct WasiBackend {
    write: BufWriter<Stdout>,
    config: Config,
    background_color: Option<RgbColor>,
}

impl WasiBackend {
    pub fn new(config: Config) -> io::Result<Self> {
        Ok(Self {
            write: BufWriter::with_capacity(BUF_SIZE, io::stdout()),
            config,
            background_color: None,
        })
    }

    fn enable_mouse_capture(&mut self) -> io::Result<()> {
        if self.config.enable_mouse_capture {
            write!(
                self.write,
                "{}{}{}{}{}",
                decset!(MouseTracking),
                decset!(ButtonEventMouse),
                decset!(AnyEventMouse),
                decset!(RXVTMouse),
                decset!(SGRMouse),
            )?;
        }
        Ok(())
    }

    fn disable_mouse_capture(&mut self) -> io::Result<()> {
        if self.config.enable_mouse_capture {
            write!(
                self.write,
                "{}{}{}{}{}",
                decreset!(MouseTracking),
                decreset!(ButtonEventMouse),
                decreset!(AnyEventMouse),
                decreset!(RXVTMouse),
                decreset!(SGRMouse),
            )?;
        }
        Ok(())
    }

    fn reset_background_color(&mut self) -> io::Result<()> {
        write!(
            self.write,
            "{}",
            Osc::ResetDynamicColor(osc::DynamicColorNumber::TextBackgroundColor)
        )
    }

    fn terminal_size() -> Rect {
        let height = std::env::var("LINES")
            .ok()
            .and_then(|value| value.parse::<u16>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(24);
        let width = std::env::var("COLUMNS")
            .ok()
            .and_then(|value| value.parse::<u16>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(80);
        Rect::new(0, 0, width, height)
    }
}

impl Backend for WasiBackend {
    fn claim(&mut self) -> io::Result<()> {
        write!(
            self.write,
            "{}{}{}{}",
            decset!(ClearAndEnableAlternateScreen),
            decset!(BracketedPaste),
            decset!(FocusTracking),
            Csi::Edit(csi::Edit::EraseInDisplay(csi::EraseInDisplay::EraseDisplay)),
        )?;
        if let Some(color) = self.background_color {
            write!(
                self.write,
                "{}",
                Osc::ChangeDynamicColors(
                    osc::DynamicColorNumber::TextBackgroundColor,
                    vec![color.into()]
                )
            )?;
        }
        self.enable_mouse_capture()?;
        self.flush()
    }

    fn reconfigure(&mut self, mut config: Config) -> io::Result<()> {
        std::mem::swap(&mut self.config, &mut config);
        if self.config.enable_mouse_capture != config.enable_mouse_capture {
            if self.config.enable_mouse_capture {
                self.enable_mouse_capture()?;
            } else {
                self.disable_mouse_capture()?;
            }
        }
        Ok(())
    }

    fn restore(&mut self) -> io::Result<()> {
        self.disable_mouse_capture()?;
        write!(
            self.write,
            "{}{}{}{}",
            Csi::Cursor(csi::Cursor::CursorStyle(CursorStyle::Default)),
            decreset!(BracketedPaste),
            decreset!(FocusTracking),
            decreset!(ClearAndEnableAlternateScreen),
        )?;
        if self.background_color.is_some() {
            self.reset_background_color()?;
        }
        self.flush()
    }

    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        let mut fg = Color::Reset;
        let mut bg = Color::Reset;
        let mut underline_color = Color::Reset;
        let mut underline_style = UnderlineStyle::Reset;
        let mut modifier = Modifier::empty();
        let mut last_pos: Option<(u16, u16)> = None;

        for (x, y, cell) in content {
            if !matches!(last_pos, Some(pos) if x == pos.0 + 1 && y == pos.1) {
                write!(
                    self.write,
                    "{}",
                    Csi::Cursor(csi::Cursor::Position {
                        col: OneBased::from_zero_based(x),
                        line: OneBased::from_zero_based(y),
                    })
                )?;
            }
            last_pos = Some((x, y));

            let mut attributes = SgrAttributes::default();
            if cell.fg != fg {
                attributes.foreground = Some(cell.fg.into());
                fg = cell.fg;
            }
            if cell.bg != bg {
                attributes.background = Some(cell.bg.into());
                bg = cell.bg;
            }
            if cell.modifier != modifier {
                attributes.modifiers = diff_modifiers(modifier, cell.modifier);
                modifier = cell.modifier;
            }

            if cell.underline_color != underline_color {
                write!(
                    self.write,
                    "{}",
                    Csi::Sgr(csi::Sgr::UnderlineColor(cell.underline_color.into()))
                )?;
                underline_color = cell.underline_color;
            }
            if cell.underline_style != underline_style {
                write!(
                    self.write,
                    "{}",
                    Csi::Sgr(csi::Sgr::Underline(cell.underline_style.into()))
                )?;
                underline_style = cell.underline_style;
            }
            if !attributes.is_empty() {
                write!(
                    self.write,
                    "{}",
                    Csi::Sgr(csi::Sgr::Attributes(attributes))
                )?;
            }

            write!(self.write, "{}", cell.symbol)?;
        }

        write!(self.write, "{}", Csi::Sgr(csi::Sgr::Reset))?;
        Ok(())
    }

    fn hide_cursor(&mut self) -> io::Result<()> {
        write!(self.write, "{}", decreset!(ShowCursor))?;
        self.flush()
    }

    fn show_cursor(&mut self, kind: CursorKind) -> io::Result<()> {
        let style = match kind {
            CursorKind::Block => CursorStyle::SteadyBlock,
            CursorKind::Bar => CursorStyle::SteadyBar,
            CursorKind::Underline => CursorStyle::SteadyUnderline,
            CursorKind::Hidden => unreachable!(),
        };
        write!(
            self.write,
            "{}{}",
            decset!(ShowCursor),
            Csi::Cursor(csi::Cursor::CursorStyle(style)),
        )?;
        self.flush()
    }

    fn set_cursor(&mut self, x: u16, y: u16) -> io::Result<()> {
        write!(
            self.write,
            "{}",
            Csi::Cursor(csi::Cursor::Position {
                col: OneBased::from_zero_based(x),
                line: OneBased::from_zero_based(y),
            })
        )?;
        self.flush()
    }

    fn clear(&mut self) -> io::Result<()> {
        write!(
            self.write,
            "{}",
            Csi::Edit(csi::Edit::EraseInDisplay(csi::EraseInDisplay::EraseDisplay))
        )?;
        self.flush()
    }

    fn size(&self) -> io::Result<Rect> {
        Ok(Self::terminal_size())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.write.flush()
    }

    fn supports_true_color(&self) -> bool {
        true
    }

    fn get_theme_mode(&self) -> Option<theme::Mode> {
        None
    }

    fn set_background_color(&mut self, color: Option<Color>) -> io::Result<()> {
        self.background_color = match color {
            Some(Color::Rgb(r, g, b)) => Some(RgbColor::new(r, g, b)),
            _ => None,
        };

        if let Some(color) = self.background_color {
            write!(
                self.write,
                "{}",
                Osc::ChangeDynamicColors(
                    osc::DynamicColorNumber::TextBackgroundColor,
                    vec![color.into()]
                )
            )
        } else {
            self.reset_background_color()
        }
    }
}

impl Drop for WasiBackend {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = self.disable_mouse_capture();
            let _ = write!(
                self.write,
                "{}{}{}{}",
                Csi::Cursor(csi::Cursor::CursorStyle(CursorStyle::Default)),
                decreset!(BracketedPaste),
                decreset!(FocusTracking),
                decreset!(ClearAndEnableAlternateScreen),
            );
            if self.background_color.is_some() {
                let _ = self.reset_background_color();
            }
            let _ = self.write.flush();
        }
    }
}

fn diff_modifiers(from: Modifier, to: Modifier) -> SgrModifiers {
    let mut modifiers = SgrModifiers::default();

    let removed = from - to;
    if removed.contains(Modifier::REVERSED) {
        modifiers |= SgrModifiers::NO_REVERSE;
    }
    if removed.contains(Modifier::BOLD) {
        modifiers |= SgrModifiers::INTENSITY_NORMAL;
        if to.contains(Modifier::DIM) {
            modifiers |= SgrModifiers::INTENSITY_DIM;
        }
    }
    if removed.contains(Modifier::DIM) {
        modifiers |= SgrModifiers::INTENSITY_NORMAL;
    }
    if removed.contains(Modifier::ITALIC) {
        modifiers |= SgrModifiers::NO_ITALIC;
    }
    if removed.contains(Modifier::CROSSED_OUT) {
        modifiers |= SgrModifiers::NO_STRIKE_THROUGH;
    }
    if removed.contains(Modifier::HIDDEN) {
        modifiers |= SgrModifiers::NO_INVISIBLE;
    }
    if removed.contains(Modifier::SLOW_BLINK) || removed.contains(Modifier::RAPID_BLINK) {
        modifiers |= SgrModifiers::BLINK_NONE;
    }

    let added = to - from;
    if added.contains(Modifier::REVERSED) {
        modifiers |= SgrModifiers::REVERSE;
    }
    if added.contains(Modifier::BOLD) {
        modifiers |= SgrModifiers::INTENSITY_BOLD;
    }
    if added.contains(Modifier::DIM) {
        modifiers |= SgrModifiers::INTENSITY_DIM;
    }
    if added.contains(Modifier::ITALIC) {
        modifiers |= SgrModifiers::ITALIC;
    }
    if added.contains(Modifier::CROSSED_OUT) {
        modifiers |= SgrModifiers::STRIKE_THROUGH;
    }
    if added.contains(Modifier::HIDDEN) {
        modifiers |= SgrModifiers::INVISIBLE;
    }
    if added.contains(Modifier::SLOW_BLINK) {
        modifiers |= SgrModifiers::BLINK_SLOW;
    }
    if added.contains(Modifier::RAPID_BLINK) {
        modifiers |= SgrModifiers::BLINK_RAPID;
    }

    modifiers
}
