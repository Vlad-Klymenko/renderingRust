use minifb::{Key, Scale, Window, WindowOptions};
use std::time::{Duration, Instant};

const W: usize = 500;
const H: usize = 500;

// Added Clone and Copy so we can pass vectors easily during clipping
#[derive(Clone, Copy)]
struct Vector3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vector3 {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    fn dot(&self, other: &Vector3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    fn cross(&self, other: &Vector3) -> Vector3 {
        Vector3 {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    fn normalise(&self) -> Vector3 {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if length == 0.0 {
            return Vector3::new(0.0, 0.0, 0.0);
        }
        Vector3 {
            x: self.x / length,
            y: self.y / length,
            z: self.z / length,
        }
    }
}

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

struct Point {
    id: usize,
    vec: Vector3,
}

struct Graph {
    points: Vec<Point>,
    neighbours: Vec<Vec<usize>>,
}

impl Graph {
    fn new() -> Self {
        Self {
            points: Vec::new(),
            neighbours: Vec::new(),
        }
    }

    fn add_point(&mut self, x: f32, y: f32, z: f32) -> usize {
        let id = self.points.len();
        self.points.push(Point {
            id,
            vec: Vector3::new(x, y, z),
        });
        self.neighbours.push(Vec::new());
        id
    }

    fn link_points(&mut self, id1: usize, id2: usize) {
        self.neighbours[id1].push(id2);
        self.neighbours[id2].push(id1);
    }
}

fn pyramidScene() -> Graph {
    let mut graph = Graph::new();
    let base_size = 10.0;
    let height = 15.0;
    // base points
    let p0 = graph.add_point(-base_size / 2.0, 0.0, -base_size / 2.0);
    let p1 = graph.add_point(base_size / 2.0, 0.0, -base_size / 2.0);
    let p2 = graph.add_point(base_size / 2.0, 0.0, base_size / 2.0);
    let p3 = graph.add_point(-base_size / 2.0, 0.0, base_size / 2.0);
    // apex point
    let apex = graph.add_point(0.0, height, 0.0);
    // link base points
    graph.link_points(p0, p1);
    graph.link_points(p1, p2);
    graph.link_points(p2, p3);
    graph.link_points(p3, p0);
    // link apex to base points
    graph.link_points(apex, p0);
    graph.link_points(apex, p1);
    graph.link_points(apex, p2);
    graph.link_points(apex, p3);

    graph
}

// --- NEW RENDERING PIPELINE FUNCTIONS ---

// 1. Transform World Space -> Camera Space
fn world_to_camera(
    p: &Vector3,
    cam_pos: &Vector3,
    cam_r: &Vector3,
    cam_u: &Vector3,
    cam_f: &Vector3,
) -> Vector3 {
    // relative position to camera
    let rel = Vector3::new(
        p.x - cam_pos.x,
        p.y - cam_pos.y,
        p.z - cam_pos.z);

    Vector3::new(
        rel.dot(cam_r), // Right
        rel.dot(cam_u), // Up
        rel.dot(cam_f)) // Forward (z depth)
}

// 2. Clip Line
// Cuts the line if it passes through the "Near Plane" (Z=0.1)
fn clip_line_z(p1: Vector3, p2: Vector3, near: f32) -> Option<(Vector3, Vector3)> {
    // Both behind camera? Don't draw.
    if p1.z < near && p2.z < near {
        return None;
    }

    // Both in front? Draw full line.
    if p1.z >= near && p2.z >= near {
        return Some((p1, p2));
    }

    // One in front, one behind. Calculate intersection point.
    let (front, back) = if p1.z > p2.z { (p1, p2) } else { (p2, p1) };

    // 't' is the percentage of the line where the intersection happens (0.0 to 1.0)
    let t = (near - back.z) / (front.z - back.z);

    let intersect = Vector3::new(
        back.x + t * (front.x - back.x),
        back.y + t * (front.y - back.y),
        near,
    );

    Some((front, intersect))
}

// 3. Project Camera Space -> Screen Coordinates (2D)
fn project_to_screen(v: &Vector3, w: f32, h: f32) -> (i32, i32) {
    let f: f32 = 40.0;
    // We can safely divide by Z now because clipping ensures Z >= 0.1
    let y1 = -(f / v.z) * v.x;
    let y2 = -(f / v.z) * v.y;

    let x = (y1 * 10.0 + w / 2.0) as i32;
    let y = (y2 * 10.0 + h / 2.0) as i32;
    (x, y)
}

// ----------------------------------------

fn drawLine(
    buffer: &mut Vec<u32>,
    w: usize,
    h: usize,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: u32,
) {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx - dy;
    let mut x = x0;
    let mut y = y0;

    loop {
        if x >= 0 && x < w as i32 && y >= 0 && y < h as i32 {
            buffer[(y as usize) * w + (x as usize)] = color;
        }

        if x == x1 && y == y1 {
            break;
        }

        let err2 = err * 2;
        if err2 > -dy {
            err -= dy;
            x += sx;
        }
        if err2 < dx {
            err += dx;
            y += sy;
        }
    }
}

fn handle_camera_input(
    window: &Window,
    cam_pos: &mut Vector3,
    cam_dir: &mut Vector3,
    yaw: &mut f32,
    pitch: &mut f32,
    dt: f32,
) {
    let move_speed = 10.0;
    let rot_speed = 1.5;
    let world_up = Vector3::new(0.0, 1.0, 0.0);

    if window.is_key_down(Key::Left) {
        *yaw -= rot_speed * dt;
    }
    if window.is_key_down(Key::Right) {
        *yaw += rot_speed * dt;
    }
    if window.is_key_down(Key::Up) {
        *pitch += rot_speed * dt;
    }
    if window.is_key_down(Key::Down) {
        *pitch -= rot_speed * dt;
    }

    let max_pitch = 1.5;
    if *pitch > max_pitch {
        *pitch = max_pitch;
    }
    if *pitch < -max_pitch {
        *pitch = -max_pitch;
    }

    let cp = pitch.cos();
    *cam_dir = Vector3::new(yaw.sin() * cp, pitch.sin(), yaw.cos() * cp);

    let forward = cam_dir.normalise();
    let right = forward.cross(&world_up).normalise();

    if window.is_key_down(Key::W) {
        cam_pos.x += forward.x * move_speed * dt;
        cam_pos.y += forward.y * move_speed * dt;
        cam_pos.z += forward.z * move_speed * dt;
    }
    if window.is_key_down(Key::S) {
        cam_pos.x -= forward.x * move_speed * dt;
        cam_pos.y -= forward.y * move_speed * dt;
        cam_pos.z -= forward.z * move_speed * dt;
    }
    if window.is_key_down(Key::A) {
        cam_pos.x += right.x * move_speed * dt;
        cam_pos.y += right.y * move_speed * dt;
        cam_pos.z += right.z * move_speed * dt;
    }
    if window.is_key_down(Key::D) {
        cam_pos.x -= right.x * move_speed * dt;
        cam_pos.y -= right.y * move_speed * dt;
        cam_pos.z -= right.z * move_speed * dt;
    }
}

fn main() {
    let graph = pyramidScene();

    let mut window = Window::new(
        "3D Wireframe - WASD to move, Arrows to look",
        W,
        H,
        WindowOptions {
            scale: Scale::X4,
            ..WindowOptions::default()
        },
    )
        .unwrap();

    window.limit_update_rate(Some(Duration::from_micros(16_666)));

    let mut buffer: Vec<u32> = vec![0; W * H];

    let mut camPosVec = Vector3::new(0.0, 5.0, -30.0);
    let mut yaw: f32 = 0.0;
    let mut pitch: f32 = 0.0;
    let mut camDirVec = Vector3::new(0.0, 0.0, 1.0);
    let mut last = Instant::now();

    while window.is_open() {
        // 1. Clear buffer
        for i in 0..buffer.len() {
            buffer[i] = rgb(0, 0, 0);
        }

        // 2. Time delta
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32();
        last = now;

        // 3. Input
        handle_camera_input(
            &window,
            &mut camPosVec,
            &mut camDirVec,
            &mut yaw,
            &mut pitch,
            dt,
        );

        // 4. Calculate Camera Matrix Basis (Only once per frame!)
        let cam_f = camDirVec.normalise();
        let world_up = Vector3::new(0.0, 1.0, 0.0);
        // If looking straight up/down, cross product fails.
        // Simple fix: if forward is too close to up, use fallback.
        let mut cam_r = cam_f.cross(&world_up);
        if cam_r.x == 0.0 && cam_r.y == 0.0 && cam_r.z == 0.0 {
            cam_r = Vector3::new(1.0, 0.0, 0.0);
        } else {
            cam_r = cam_r.normalise();
        }
        let cam_u = cam_r.cross(&cam_f).normalise();

        // 5. Render Loop
        for (i, point) in graph.points.iter().enumerate() {
            // Transform point A to camera space
            let p1_cam = world_to_camera(&point.vec, &camPosVec, &cam_r, &cam_u, &cam_f);

            for &neighbour_id in &graph.neighbours[i] {
                // Optimization: Avoid drawing the same line twice (A->B and B->A)
                if i > neighbour_id {
                    continue;
                }

                let neighbour = &graph.points[neighbour_id];

                // Transform point B to camera space
                let p2_cam = world_to_camera(&neighbour.vec, &camPosVec, &cam_r, &cam_u, &cam_f);

                // CLIP against near plane (0.1)
                // This ensures we never project anything with Z <= 0
                if let Some((c1, c2)) = clip_line_z(p1_cam, p2_cam, 0.1) {

                    // Project valid segment to screen
                    let (x0, y0) = project_to_screen(&c1, W as f32, H as f32);
                    let (x1, y1) = project_to_screen(&c2, W as f32, H as f32);

                    drawLine(&mut buffer, W, H, x0, y0, x1, y1, rgb(255, 255, 255));
                }
            }
        }

        window.update_with_buffer(&buffer, W, H).unwrap();
    }
}