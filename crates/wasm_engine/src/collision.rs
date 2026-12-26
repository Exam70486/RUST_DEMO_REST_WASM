// crates/wasm_engine/src/collision.rs
#[derive(Clone, Copy, Debug)]
pub struct CollisionParams {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub radius: f64,
    pub mass: f64,
    pub gravity: f64,
    pub friction: f64,
    pub restitution: f64,
    pub width: f64,
    pub height: f64,
    pub collision_count: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct CollisionSnapshot {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub speed: f64,
    pub kinetic_energy: f64,
    pub potential_energy: f64,
    pub total_energy: f64,
    pub momentum: f64,
    pub collision_count: i32,
    pub stopped: bool,
}

pub fn step_collision(p: CollisionParams) -> CollisionSnapshot {
    let mut x = p.x;
    let mut y = p.y;
    let mut vx = p.vx;
    let mut vy = p.vy;
    let mut collision_count = p.collision_count;

    vy += p.gravity;
    x += vx;
    y += vy;

    let mut hit_x = false;
    let mut hit_y = false;

    if x + p.radius > p.width {
        x = p.width - p.radius;
        vx = -vx * p.restitution;
        if vx.abs() < 0.1 { vx = 0.0; }
        hit_x = true;
    } else if x - p.radius < 0.0 {
        x = p.radius;
        vx = -vx * p.restitution;
        if vx.abs() < 0.1 { vx = 0.0; }
        hit_x = true;
    }

    if y + p.radius > p.height {
        y = p.height - p.radius;
        vy = -vy * p.restitution;
        vx *= p.friction;
        if vy.abs() < 0.1 { vy = 0.0; }
        hit_y = true;
    } else if y - p.radius < 0.0 {
        y = p.radius;
        vy = -vy * p.restitution;
        if vy.abs() < 0.1 { vy = 0.0; }
        hit_y = true;
    }

    if hit_x || hit_y {
        collision_count += 1;
    }

    let stopped = vx.abs() < 0.1 && vy.abs() < 0.1;
    if stopped {
        vx = 0.0;
        vy = 0.0;
    }

    let speed = (vx * vx + vy * vy).sqrt();
    let kinetic_energy = 0.5 * p.mass * speed * speed;
    let height = p.height - y;
    let potential_energy = p.mass * p.gravity * height;
    let total_energy = kinetic_energy + potential_energy;
    let momentum = p.mass * speed;

    CollisionSnapshot {
        x, y, vx, vy, speed,
        kinetic_energy, potential_energy, total_energy, momentum,
        collision_count, stopped,
    }
}