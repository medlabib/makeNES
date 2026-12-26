use std::io::Cursor;

use tetanes_core::{
    common::ResetKind,
    control_deck::{Config, ControlDeck},
    input::{JoypadBtn, Player},
    video::Frame,
};
use wasm_bindgen::prelude::*;

/// Minimal WebAssembly wrapper around `tetanes-core::ControlDeck`.
///
/// Supports iNES 1.0 and NES 2.0 ROMs, including NROM (0), MMC1 (1), UxROM (2),
/// CNROM (3), MMC3 (4), and UNROM 512 (30 / 32 KB CHR-RAM).
#[wasm_bindgen]
pub struct NesEmulator {
    deck: ControlDeck,
    frame: Vec<u8>,
}

#[wasm_bindgen]
impl NesEmulator {
    #[wasm_bindgen(constructor)]
    pub fn new(sample_rate: f32) -> Self {
        let cfg = Config::default().with_sram_dir(None);
        let mut deck = ControlDeck::with_config(cfg);
        if sample_rate.is_finite() && sample_rate >= 8_000.0 {
            deck.set_sample_rate(sample_rate);
        }
        Self {
            deck,
            frame: vec![0u8; Frame::SIZE],
        }
    }

    pub fn load_rom(&mut self, name: &str, bytes: &[u8]) -> Result<String, JsValue> {
        let mut cursor = Cursor::new(bytes);
        let loaded = self
            .deck
            .load_rom(name, &mut cursor)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.deck.clear_audio_samples();
        Ok(loaded.name)
    }

    pub fn step_frame(&mut self) -> Result<(), JsValue> {
        let _ = self
            .deck
            .clock_frame()
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let fb = self.deck.frame_buffer();
        self.frame.copy_from_slice(fb);
        Ok(())
    }

    pub fn frame_ptr(&self) -> *const u8 {
        self.frame.as_ptr()
    }

    pub fn frame_len(&self) -> usize {
        self.frame.len()
    }

    pub fn drain_audio(&mut self) -> Vec<f32> {
        let samples = self.deck.audio_samples().to_vec();
        self.deck.clear_audio_samples();
        samples
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        if sample_rate.is_finite() && sample_rate >= 8_000.0 {
            self.deck.set_sample_rate(sample_rate);
        }
    }

    /// Button indices: 0=A, 1=B, 2=Select, 3=Start, 4=Up, 5=Down, 6=Left, 7=Right.
    pub fn set_button(&mut self, player: u8, button: u8, pressed: bool) {
        let slot = match player {
            0 => Player::One,
            1 => Player::Two,
            _ => return,
        };
        let btn = match button {
            0 => JoypadBtn::A,
            1 => JoypadBtn::B,
            2 => JoypadBtn::Select,
            3 => JoypadBtn::Start,
            4 => JoypadBtn::Up,
            5 => JoypadBtn::Down,
            6 => JoypadBtn::Left,
            7 => JoypadBtn::Right,
            _ => return,
        };
        self.deck.joypad_mut(slot).set_button(btn, pressed);
    }

    pub fn clear_buttons(&mut self) {
        for slot in [Player::One, Player::Two] {
            let pad = self.deck.joypad_mut(slot);
            for btn in [
                JoypadBtn::A,
                JoypadBtn::B,
                JoypadBtn::Select,
                JoypadBtn::Start,
                JoypadBtn::Up,
                JoypadBtn::Down,
                JoypadBtn::Left,
                JoypadBtn::Right,
            ] {
                pad.set_button(btn, false);
            }
        }
    }

    pub fn reset(&mut self, hard: bool) {
        self.deck
            .reset(if hard { ResetKind::Hard } else { ResetKind::Soft });
        self.deck.clear_audio_samples();
    }
}
