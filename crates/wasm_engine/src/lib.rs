use wasm_bindgen::prelude::*;

// crates/wasm_engine/src/lib.rs
mod fractals;
use fractals::{CANVAS_HEIGHT, CANVAS_WIDTH};

pub mod algorithms;
pub use algorithms::run_random_dijkstra;

// crates/wasm_engine/src/lib.rs
mod collision;

/// JS/Angular-facing entry point exported by wasm-bindgen.
#[wasm_bindgen]
pub fn wasm_run_random_dijkstra() -> String {
    algorithms::run_random_dijkstra()
}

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

#[wasm_bindgen]
pub struct CollisionEngine {
    out: [f64; 10], // [x, y, vx, vy, speed, ke, pe, total, momentum, collision_count]
    stopped: u8,
}

#[wasm_bindgen]
impl CollisionEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> CollisionEngine {
        CollisionEngine { out: [0.0; 10], stopped: 0 }
    }

    pub fn state_ptr(&self) -> *const f64 { self.out.as_ptr() }
    pub fn is_stopped(&self) -> bool { self.stopped != 0 }

    pub fn step(
        &mut self,
        x: f64, y: f64, vx: f64, vy: f64,
        radius: f64, mass: f64, gravity: f64, friction: f64, restitution: f64,
        width: f64, height: f64, collision_count: i32,
    ) {
        let s = collision::step_collision(collision::CollisionParams {
            x, y, vx, vy, radius, mass, gravity, friction, restitution, width, height, collision_count,
        });
        self.out = [
            s.x, s.y, s.vx, s.vy, s.speed,
            s.kinetic_energy, s.potential_energy, s.total_energy, s.momentum,
            s.collision_count as f64,
        ];
        self.stopped = u8::from(s.stopped);
    }
}