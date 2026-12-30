//! Firmware targets are data, never Cargo fragments, commands or Rust source.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

const BOARDS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/boards.rs"));

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EspChip {
    Esp32c3,
    Esp32c6,
    Esp32h2,
}

impl EspChip {
    const ALL: [Self; 3] = [Self::Esp32c3, Self::Esp32c6, Self::Esp32h2];

    /// Shared by the HAL, bootloader, generated workspace and flasher.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Esp32c3 => "esp32c3",
            Self::Esp32c6 => "esp32c6",
            Self::Esp32h2 => "esp32h2",
        }
    }

    #[must_use]
    pub const fn rust_target(self) -> &'static str {
        match self {
            Self::Esp32c3 => "riscv32imc-unknown-none-elf",
            Self::Esp32c6 | Self::Esp32h2 => "riscv32imac-unknown-none-elf",
        }
    }

    // The HAL's GPIO set is not contiguous on H2. Board routing and reserved
    // pins still need to be checked against the particular module's schematic.
    fn has_gpio(self, pin: u8) -> bool {
        match self {
            Self::Esp32c3 => pin <= 21,
            Self::Esp32c6 => pin <= 30,
            Self::Esp32h2 => matches!(pin, 0..=14 | 22..=27),
        }
    }
}

/// Portable package requirements, bound to one board before code generation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct FirmwareTarget {
    required_pins: BTreeSet<String>,
    pub(crate) board: Option<Board>,
}

impl FirmwareTarget {
    pub(crate) fn parse(pins: Option<&toml::Value>) -> Result<Self, String> {
        let mut required_pins = BTreeSet::new();
        if let Some(pins) = pins {
            let values = pins
                .as_array()
                .ok_or("`required-pins` must be an array of pin names")?;
            for value in values {
                let name = value
                    .as_str()
                    .ok_or("`required-pins` must contain only strings")?;
                if !crate::package::is_kebab_segment(name) {
                    return Err(format!(
                        "invalid required pin `{name}`; use lowercase kebab-case"
                    ));
                }
                if !required_pins.insert(name.to_owned()) {
                    return Err(format!("duplicate required pin `{name}`"));
                }
            }
        }
        Ok(Self {
            required_pins,
            board: None,
        })
    }

    /// Bind the board for this compilation, discarding any previous selection.
    ///
    /// # Errors
    /// Reports all missing pin names and leaves the target unbound.
    pub fn select_board(&mut self, board: Board) -> Result<(), String> {
        self.board = None;
        let missing = self
            .required_pins
            .iter()
            .filter(|name| !board.pins.contains_key(*name))
            .map(String::as_str)
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(format!("missing required pins: {}", missing.join(", ")));
        }
        self.board = Some(board);
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    pub chip: EspChip,
    pins: BTreeMap<String, u8>,
}

impl Board {
    /// Resolve a compiled-in board or a bare chip without board pin assignments.
    ///
    /// # Errors
    /// Returns an error for an unknown name or invalid board description.
    pub fn named(name: &str) -> Result<Self, String> {
        if let Some(chip) = EspChip::ALL.into_iter().find(|chip| chip.name() == name) {
            return Ok(Self {
                chip,
                pins: BTreeMap::new(),
            });
        }
        if let Some((_, text)) = BOARDS.iter().find(|(id, _)| *id == name) {
            return Self::parse(text).map_err(|error| format!("board `{name}`: {error}"));
        }
        let names = EspChip::ALL
            .into_iter()
            .map(EspChip::name)
            .chain(BOARDS.iter().map(|(id, _)| *id))
            .collect::<Vec<_>>();
        Err(format!(
            "unknown firmware board or chip `{name}`; expected one of: {}",
            names.join(", ")
        ))
    }

    /// Parse the same data format for bundled boards and explicit local files.
    ///
    /// # Errors
    /// Rejects unsupported chips, invalid names, unavailable and repeated GPIOs.
    pub fn parse(text: &str) -> Result<Self, String> {
        let board: Self = toml::from_str(text).map_err(|error| error.to_string())?;
        if board.pins.is_empty() {
            return Err("a board needs at least one named GPIO in [pins]".to_owned());
        }
        let mut used = 0_u32;
        for (name, &pin) in &board.pins {
            if !crate::package::is_kebab_segment(name) {
                return Err(format!(
                    "invalid pin name `{name}`; use lowercase kebab-case"
                ));
            }
            if !board.chip.has_gpio(pin) {
                return Err(format!("GPIO{pin} is unavailable on {}", board.chip.name()));
            }
            if used & (1 << pin) != 0 {
                return Err(format!("GPIO{pin} is assigned more than once"));
            }
            used |= 1 << pin;
        }
        Ok(board)
    }

    /// Use the resolved wiring, not a user-supplied path or TOML formatting.
    #[must_use]
    pub fn workspace_key(&self) -> String {
        let mut hash = crate::cache_io::HashWriter::new();
        hash.part(self.chip.name().as_bytes());
        for (name, &pin) in &self.pins {
            hash.part(name.as_bytes());
            hash.part(&[pin]);
        }
        hash.finish_hex()
    }

    pub(crate) fn append_startup(&self, header: &mut String) {
        header.push_str(include_str!("runtime/esp.rs"));
        // Keep the HAL's ownership checks: expand to a field move at the use
        // site, not a runtime lookup or an unsafe second peripheral handle.
        let mut bindings = String::from("#[allow(unused_macros)]\nmacro_rules! terrane_pin {\n");
        for (name, pin) in &self.pins {
            writeln!(bindings, "    ($p:ident, {name:?}) => {{ $p.GPIO{pin} }};").unwrap();
            writeln!(
                bindings,
                "    ({name:?}) => {{ ::esp_hal::peripherals::GPIO{pin}<'static> }};"
            )
            .unwrap();
        }
        bindings.push_str(
            r#"    ($p:ident, $name:literal) => { compile_error!(concat!("board has no pin named ", $name)) };
    ($name:literal) => { compile_error!(concat!("board has no pin named ", $name)) };
}
"#,
        );
        header.push_str(
            &crate::rust_ir::canonicalize_rust(&bindings)
                .expect("validated pin names and numbers produce a Rust macro"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_boards_resolve_by_filename() {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/boards");
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if !path.extension().is_some_and(|ext| ext == "toml") {
                continue;
            }
            let id = path.file_stem().unwrap().to_str().unwrap();
            assert!(crate::package::is_kebab_segment(id) && id != "host", "{id}");
            assert!(!EspChip::ALL.iter().any(|chip| chip.name() == id), "{id}");
            let board = Board::named(id).unwrap();
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(board, Board::parse(&text).unwrap(), "{id}");
        }
    }

    #[test]
    fn rejects_ambiguous_or_impossible_wiring() {
        for (chip, pins, message) in [
            ("esp32c3", "tx = 22", "GPIO22"),
            ("esp32h2", "tx = 15", "GPIO15"),
            ("esp32c6", "tx = 31", "GPIO31"),
            ("esp32c6", "", "at least one named GPIO"),
            ("esp32c6", "tx = 8\nrx = 8", "more than once"),
            ("esp32c6", "'bad pin' = 8", "invalid pin name"),
            ("esp32", "tx = 1", "unknown variant"),
        ] {
            let text = format!("chip = '{chip}'\n[pins]\n{pins}");
            let error = Board::parse(&text).unwrap_err();
            assert!(error.contains(message), "{error}");
        }
        let text = "chip = 'esp32c6'\ncommand = 'flash'\n[pins]\ntx = 16";
        assert!(Board::parse(text).unwrap_err().contains("unknown field"));
    }
}
