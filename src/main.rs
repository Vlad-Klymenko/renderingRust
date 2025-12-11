use minifb::{Scale, Window, WindowOptions, Key};
use std::time::Duration;

const W: usize = 250;
const H: usize = 250;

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

fn coordToIndex(w: i32, h: i32, vec: Vector3) -> i32  {
    let x = vec.x as i32;
    let y = vec.y as i32;
    let z = vec.z as i32;
    return x + y * w + z * w * h;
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
    // new graph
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



fn pointToScreen(p: &Point, camLoc: &Vector3, camDir: &Vector3) -> Vec<f32> {
    // set pos to relative to camera

    let relPosVec = Vector3::new(
                        p.vec.x - camLoc.x,
                        p.vec.y - camLoc.y,
                        p.vec.z - camLoc.z
    );

    // define relative camera basis vectors
    let camF = camDir.normalise();
    let worldUp = Vector3::new(0.0, 1.0, 0.0);
    let camR = camF.cross(&worldUp).normalise();
    let camU = camR.cross(&camF).normalise();

    // transform point to camera space
    let transformedVec = Vector3::new(
        relPosVec.dot(&camR),
        relPosVec.dot(&camU),
        relPosVec.dot(&camF),
    );

    if transformedVec.z <= 0.1 {
        return vec![9999.0, 9999.0]; // behind camera or too close
    }

    let f: f32 = 20.0;
    let y1 = -(f/transformedVec.z) * transformedVec.x;
    let y2 = -(f/transformedVec.z) * transformedVec.y;

    return vec![y1, y2];
}

// point to screen projection with camera position and direction
// fn pointToScreen(p: &Point, cam: Vec<f32>, cam_dir: Vec<f32>) -> Vec<f32> {
//     // set to relative to camera
//     let x1 = p.x - cam[0];
//     let x2 = p.y - cam[1];
//     let x3 = p.z - cam[2];
//
//     // simple perspective projection
//     let f: f32 = 2.0;
//     let y1 = -(f/x3) * x1;
//     let y2 = -(f/x3) * x2;
//
//     return vec![y1, y2];
// }

// Bresenham’s line algorithm
fn drawLine(buffer: &mut Vec<u32>, w: usize, h: usize, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
    // difference between points components
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();

    // step direction per axis
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx - dy;
    let mut x = x0;
    let mut y = y0;

    loop {
        // set pixel
        if x >= 0 && x < w as i32 && y >= 0 && y < h as i32 {
            buffer[(y as usize) * w + (x as usize)] = color;
        }

        // check if reached end point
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

use std::time::Instant;

fn handle_camera_input(
    window: &Window,
    cam_pos: &mut Vector3,
    cam_dir: &mut Vector3,
    yaw: &mut f32,
    pitch: &mut f32,
    dt: f32,
) {
    let move_speed = 10.0; // units per second
    let rot_speed = 1.5; // radians per second
    let world_up = Vector3::new(0.0, 1.0, 0.0);

    // rotation via arrow keys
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
    // clamp pitch to avoid gimbal flip
    let max_pitch = 1.49f32;
    if *pitch > max_pitch { *pitch = max_pitch; }
    if *pitch < -max_pitch { *pitch = -max_pitch; }

    // rebuild cam_dir from yaw/pitch (yaw = around Y, pitch = up/down)
    let cp = pitch.cos();
    *cam_dir = Vector3::new(yaw.sin() * cp, pitch.sin(), yaw.cos() * cp);

    // movement via WASD (forward/back, strafe)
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
        cam_pos.x -= right.x * move_speed * dt;
        cam_pos.y -= right.y * move_speed * dt;
        cam_pos.z -= right.z * move_speed * dt;
    }
    if window.is_key_down(Key::D) {
        cam_pos.x += right.x * move_speed * dt;
        cam_pos.y += right.y * move_speed * dt;
        cam_pos.z += right.z * move_speed * dt;
    }
}

fn main() {
    let graph = pyramidScene();

    let mut window = Window::new(
        "100x100 pixel buffer",
        W,
        H,
        WindowOptions {
            scale: Scale::X8, // make it visible; use X1 for a tiny 100x100 window
            ..WindowOptions::default()
        },
    )
    .unwrap();

    // Reduce CPU usage
    window.limit_update_rate(Some(Duration::from_micros(16_666))); // ~60 FPS

    let mut buffer: Vec<u32> = vec![0; W * H];

    let mut camPosVec = Vector3::new(0.0, 5.0, -20.0);
    let mut yaw: f32 = 0.0;
    let mut pitch: f32 = 0.0;
    let mut camDirVec = Vector3::new(0.0, 0.0, 1.0);
    let mut last = Instant::now();

    while window.is_open() {
        // clear buffer
        for i in 0..buffer.len() {
            buffer[i] = rgb(0, 0, 0);
        }

        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32();
        last = now;

        handle_camera_input(&window, &mut camPosVec, &mut camDirVec, &mut yaw, &mut pitch, dt);

        // draw lines for each edge in the graph
        for (i, point) in graph.points.iter().enumerate() {
            let screenPos = pointToScreen(point, &camPosVec, &camDirVec);
            let x0 = (screenPos[0] * 10.0 + (W as f32) / 2.0) as i32;
            let y0 = (screenPos[1] * 10.0 + (H as f32) / 2.0) as i32;

            for &neighbour_id in &graph.neighbours[i] {
                let neighbour = &graph.points[neighbour_id];
                let neighbourScreenPos = pointToScreen(neighbour, &camPosVec, &camDirVec);
                let x1 = (neighbourScreenPos[0] * 10.0 + (W as f32) / 2.0) as i32;
                let y1 = (neighbourScreenPos[1] * 10.0 + (H as f32) / 2.0) as i32;

                drawLine(&mut buffer, W, H, x0, y0, x1, y1, rgb(255, 255, 255));
            }
        }

        window.update_with_buffer(&buffer, W, H).unwrap();
    }
}
