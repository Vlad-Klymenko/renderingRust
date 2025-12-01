use minifb::{Scale, Window, WindowOptions};
use std::time::Duration;

const W: usize = 100;
const H: usize = 100;



fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

fn coordToIndex(w: i32, h: i32, xyz: Vec<i32>) -> i32  {
    let x = xyz[0];
    let y = xyz[1];
    let z = xyz[2];
    return x + y * w + z * w * h;
}

struct Point {
    id: usize,
    x: f32,
    y: f32,
    z: f32,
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
        self.points.push(Point { id, x, y, z });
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

fn pointToScreen(p: &Point, camx: f32, camy: f32, camz: f32) -> Vec<f32> {
    // set to relative to camera
    let x1 = p.x - camx;
    let x2 = p.y - camy;
    let x3 = p.z - camz;


    let f: f32 = 2.0;
    let y1 = -(f/x3) * x1;
    let y2 = -(f/x3) * x2;

    return vec![y1, y2];
}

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
    let mut camx = 0.0;
    let camy = 5.0;
    let camz = -20.0;
    let mut camxLeft: bool = true;

    while window.is_open() {
        // clear buffer
        for i in 0..buffer.len() {
            buffer[i] = rgb(0, 0, 0);
        }

        if camxLeft == true {
            camx += 0.1;
        } else {
            camx -= 0.1;
        }

        if camx > 20.0 {
            camxLeft = false;
        } else if camx < -20.0 {
            camxLeft = true;
        }

        // draw lines for each edge in the graph
        for (i, point) in graph.points.iter().enumerate() {
            let screen_pos = pointToScreen(point, camx, camy, camz);
            let x0 = (screen_pos[0] * 10.0 + (W as f32) / 2.0) as i32;
            let y0 = (screen_pos[1] * 10.0 + (H as f32) / 2.0) as i32;

            for &neigh_id in &graph.neighbours[i] {
                let neigh_point = &graph.points[neigh_id];
                let neigh_screen_pos = pointToScreen(neigh_point, camx, camy, camz);
                let x1 = (neigh_screen_pos[0] * 10.0 + (W as f32) / 2.0) as i32;
                let y1 = (neigh_screen_pos[1] * 10.0 + (H as f32) / 2.0) as i32;

                drawLine(&mut buffer, W, H, x0, y0, x1, y1, rgb(255, 255, 255));
            }
        }

        window.update_with_buffer(&buffer, W, H).unwrap();
    }
}
