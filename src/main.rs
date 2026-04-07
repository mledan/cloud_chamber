use macroquad::prelude::*;
use ::rand::Rng;

// ── Particle types found in a real cloud chamber ────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum ParticleKind {
    Alpha,      // thick, short, straight — from radioactive decay
    Beta,       // thin, long, curved      — electrons / positrons
    Muon,       // long, thin, very straight — cosmic rays
}

// ── A single particle leaving a vapor trail ─────────────────────────────────

struct Particle {
    kind: ParticleKind,
    pos: Vec2,
    vel: Vec2,
    trail: Vec<Vec2>,
    age: f32,
    lifetime: f32,
    thickness: f32,
    color: Color,
    curvature: f32,       // simulates magnetic field deflection
    energy: f32,          // decreases over time, slows the particle
}

impl Particle {
    fn new(kind: ParticleKind, origin: Vec2, _screen_w: f32, _screen_h: f32) -> Self {
        let mut rng = ::rand::thread_rng();

        let angle = rng.gen_range(0.0..std::f32::consts::TAU);

        let (speed, lifetime, thickness, color, curvature, energy) = match kind {
            ParticleKind::Alpha => {
                let speed = rng.gen_range(80.0..160.0);
                let lifetime = rng.gen_range(1.2..2.5);
                let thickness = rng.gen_range(2.5..4.5);
                let color = Color::new(1.0, 1.0, 0.95, 0.9);
                let curvature = rng.gen_range(-0.1..0.1);
                (speed, lifetime, thickness, color, curvature, 1.0)
            }
            ParticleKind::Beta => {
                let speed = rng.gen_range(200.0..400.0);
                let lifetime = rng.gen_range(2.0..4.5);
                let thickness = rng.gen_range(0.8..1.8);
                let color = Color::new(0.85, 0.9, 1.0, 0.8);
                let curvature = rng.gen_range(-0.6..0.6);
                (speed, lifetime, thickness, color, curvature, 1.0)
            }
            ParticleKind::Muon => {
                let speed = rng.gen_range(300.0..500.0);
                let lifetime = rng.gen_range(3.0..6.0);
                let thickness = rng.gen_range(0.5..1.2);
                let color = Color::new(0.8, 0.85, 1.0, 0.7);
                let curvature = rng.gen_range(-0.02..0.02);
                (speed, lifetime, thickness, color, curvature, 1.0)
            }
        };

        let vel = Vec2::new(angle.cos() * speed, angle.sin() * speed);

        Particle {
            kind,
            pos: origin,
            vel,
            trail: vec![origin],
            age: 0.0,
            lifetime,
            thickness,
            color,
            curvature,
            energy,
        }
    }

    fn update(&mut self, dt: f32) {
        self.age += dt;
        self.energy = (1.0 - self.age / self.lifetime).max(0.0);

        // Rotate velocity by curvature (magnetic field effect)
        let angle = self.curvature * dt;
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        let new_vx = self.vel.x * cos_a - self.vel.y * sin_a;
        let new_vy = self.vel.x * sin_a + self.vel.y * cos_a;
        self.vel = Vec2::new(new_vx, new_vy);

        // Alpha particles decelerate more aggressively (heavy, short range)
        let drag = match self.kind {
            ParticleKind::Alpha => 0.985,
            ParticleKind::Beta => 0.997,
            ParticleKind::Muon => 0.999,
        };
        self.vel *= drag;

        self.pos += self.vel * dt * self.energy;
        self.trail.push(self.pos);
    }

    fn is_alive(&self) -> bool {
        self.age < self.lifetime
    }

    fn draw(&self) {
        if self.trail.len() < 2 {
            return;
        }

        let total_points = self.trail.len();
        for i in 1..total_points {
            let t = i as f32 / total_points as f32;
            // Newer segments are brighter
            let fade = t * (1.0 - (self.age / self.lifetime).min(1.0));

            // Trail gets thinner toward the tail
            let seg_thickness = self.thickness * (0.3 + 0.7 * t);

            let mut c = self.color;
            c.a = fade * self.color.a;

            // Add a subtle glow by drawing a wider, more transparent line underneath
            let mut glow_c = c;
            glow_c.a *= 0.3;
            draw_line(
                self.trail[i - 1].x,
                self.trail[i - 1].y,
                self.trail[i].x,
                self.trail[i].y,
                seg_thickness * 3.0,
                glow_c,
            );

            draw_line(
                self.trail[i - 1].x,
                self.trail[i - 1].y,
                self.trail[i].x,
                self.trail[i].y,
                seg_thickness,
                c,
            );
        }
    }
}

// ── Fog / mist droplet — the supersaturated alcohol vapor ───────────────────

struct FogDroplet {
    pos: Vec2,
    vel: Vec2,
    size: f32,
    alpha: f32,
    drift_phase: f32,
}

impl FogDroplet {
    fn new(screen_w: f32, screen_h: f32) -> Self {
        let mut rng = ::rand::thread_rng();
        FogDroplet {
            pos: Vec2::new(
                rng.gen_range(0.0..screen_w),
                rng.gen_range(0.0..screen_h),
            ),
            vel: Vec2::new(rng.gen_range(-3.0..3.0), rng.gen_range(-8.0..-1.0)),
            size: rng.gen_range(1.0..3.5),
            alpha: rng.gen_range(0.02..0.08),
            drift_phase: rng.gen_range(0.0..std::f32::consts::TAU),
        }
    }

    fn update(&mut self, dt: f32, time: f32, screen_w: f32, screen_h: f32) {
        // Slow, drifting motion like alcohol mist
        self.pos.x += self.vel.x * dt + (time * 0.5 + self.drift_phase).sin() * 0.3;
        self.pos.y += self.vel.y * dt;

        // Wrap around
        if self.pos.y < -5.0 {
            self.pos.y = screen_h + 5.0;
        }
        if self.pos.x < -5.0 {
            self.pos.x = screen_w + 5.0;
        } else if self.pos.x > screen_w + 5.0 {
            self.pos.x = -5.0;
        }
    }

    fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, self.size, Color::new(0.7, 0.75, 0.85, self.alpha));
    }
}

// ── Radioactive source marker ───────────────────────────────────────────────

fn draw_source(x: f32, y: f32, time: f32) {
    let pulse = 0.5 + 0.5 * (time * 2.0).sin();
    let r = 6.0 + pulse * 2.0;

    // Outer glow
    draw_circle(x, y, r * 3.0, Color::new(0.2, 1.0, 0.2, 0.04 + pulse * 0.02));
    draw_circle(x, y, r * 2.0, Color::new(0.3, 1.0, 0.3, 0.06 + pulse * 0.03));

    // Core
    draw_circle(x, y, r, Color::new(0.4, 0.9, 0.3, 0.15 + pulse * 0.1));
    draw_circle(x, y, r * 0.5, Color::new(0.5, 1.0, 0.4, 0.3));
}

// ── Main ────────────────────────────────────────────────────────────────────

#[macroquad::main("Cloud Chamber")]
async fn main() {
    let mut particles: Vec<Particle> = Vec::new();
    let mut fog: Vec<FogDroplet> = Vec::new();
    let mut time: f32 = 0.0;
    let mut rng = ::rand::thread_rng();

    // Spawn timer for automatic particle emission
    let mut next_spawn: f32 = 0.0;
    let mut next_cosmic: f32 = rng.gen_range(2.0..5.0);

    // Initialize fog
    let sw = screen_width();
    let sh = screen_height();
    for _ in 0..300 {
        fog.push(FogDroplet::new(sw, sh));
    }

    loop {
        let dt = get_frame_time().min(0.05);
        time += dt;

        let sw = screen_width();
        let sh = screen_height();

        // Radioactive source position (bottom center)
        let source = Vec2::new(sw * 0.5, sh * 0.75);

        // ── Spawn particles from the source ─────────────────────────────
        next_spawn -= dt;
        if next_spawn <= 0.0 {
            let kind = if rng.gen_range(0.0..1.0) < 0.6 {
                ParticleKind::Alpha
            } else {
                ParticleKind::Beta
            };

            // Emit 1-3 particles in a burst
            let burst = rng.gen_range(1..=3);
            for _ in 0..burst {
                let jitter = Vec2::new(rng.gen_range(-5.0..5.0), rng.gen_range(-5.0..5.0));
                particles.push(Particle::new(kind, source + jitter, sw, sh));
            }

            next_spawn = rng.gen_range(0.15..0.8);
        }

        // ── Spawn cosmic ray muons from random edges ────────────────────
        next_cosmic -= dt;
        if next_cosmic <= 0.0 {
            let edge = rng.gen_range(0..4);
            let origin = match edge {
                0 => Vec2::new(rng.gen_range(0.0..sw), 0.0),       // top
                1 => Vec2::new(sw, rng.gen_range(0.0..sh)),        // right
                2 => Vec2::new(rng.gen_range(0.0..sw), sh),        // bottom
                _ => Vec2::new(0.0, rng.gen_range(0.0..sh)),       // left
            };
            particles.push(Particle::new(ParticleKind::Muon, origin, sw, sh));
            next_cosmic = rng.gen_range(1.5..4.0);
        }

        // ── Click to create a burst ─────────────────────────────────────
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let click_pos = Vec2::new(mx, my);
            let burst_count = rng.gen_range(5..15);
            for _ in 0..burst_count {
                let kind = match rng.gen_range(0..3) {
                    0 => ParticleKind::Alpha,
                    1 => ParticleKind::Beta,
                    _ => ParticleKind::Muon,
                };
                let jitter = Vec2::new(rng.gen_range(-3.0..3.0), rng.gen_range(-3.0..3.0));
                particles.push(Particle::new(kind, click_pos + jitter, sw, sh));
            }
        }

        // ── Update ──────────────────────────────────────────────────────
        for p in &mut particles {
            p.update(dt);
        }
        particles.retain(|p| p.is_alive());

        for f in &mut fog {
            f.update(dt, time, sw, sh);
        }

        // ── Draw ────────────────────────────────────────────────────────
        // Dark background — like looking into a real chamber
        clear_background(Color::new(0.02, 0.02, 0.04, 1.0));

        // Subtle gradient overlay (cooler at top, warmer at bottom — temperature gradient)
        for y_band in 0..20 {
            let t = y_band as f32 / 20.0;
            let band_h = sh / 20.0;
            draw_rectangle(
                0.0,
                t * sh,
                sw,
                band_h + 1.0,
                Color::new(0.0, 0.02 * (1.0 - t), 0.04 * t, 0.15),
            );
        }

        // Fog / mist layer
        for f in &fog {
            f.draw();
        }

        // Particle trails
        for p in &particles {
            p.draw();
        }

        // Radioactive source indicator
        draw_source(source.x, source.y, time);

        // ── HUD ─────────────────────────────────────────────────────────
        draw_text("CLOUD CHAMBER", 12.0, 24.0, 20.0, Color::new(0.5, 0.6, 0.7, 0.5));
        draw_text(
            &format!("particles: {}", particles.len()),
            12.0,
            44.0,
            16.0,
            Color::new(0.4, 0.5, 0.6, 0.4),
        );
        draw_text(
            "click anywhere to create a burst",
            12.0,
            sh - 12.0,
            14.0,
            Color::new(0.4, 0.5, 0.6, 0.3),
        );

        // Quit on Escape
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        next_frame().await;
    }
}
