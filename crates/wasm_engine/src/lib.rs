// crates/wasm_engine/src/lib.rs
mod fractals;

use fractals::{CANVAS_HEIGHT, CANVAS_WIDTH};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct FractalEngine {
    buffer: Vec<f64>,
}

#[wasm_bindgen]
impl FractalEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> FractalEngine {
        FractalEngine {
            buffer: Vec::with_capacity(CANVAS_WIDTH * CANVAS_HEIGHT * 3),
        }
    }

    pub fn buffer_ptr(&self) -> *const f64 {
        self.buffer.as_ptr()
    }

    pub fn buffer_len(&self) -> usize {
        self.buffer.len()
    }

    pub fn generate(
        &mut self,
        kind: u8,
        x_min: f64,
        x_max: f64,
        y_min: f64,
        y_max: f64,
        max_iterations: i32,
    ) -> Result<(), JsValue> {
        self.buffer.clear();

        match kind {
            1 => fractals::generate_mandelbrot(&mut self.buffer, x_min, x_max, y_min, y_max, max_iterations),
            2 => fractals::generate_julia(&mut self.buffer, x_min, x_max, y_min, y_max, max_iterations),
            3 => fractals::generate_leaf(&mut self.buffer),
            _ => return Err(JsValue::from_str("Invalid fractal kind")),
        }

        Ok(())
    }
}