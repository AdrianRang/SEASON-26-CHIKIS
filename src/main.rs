use std::f32::consts::PI;

use macroquad::ui::root_ui;
use macroquad::{input, prelude::*};
use macroquad::ui::{
    hash, widgets,
};

mod util;

const WIDTH: f32 = 500.0;
const HEIGHT: f32 = 500.0;

#[derive(Debug)]
enum DisplayType {
    OUTPUT,
    TRUE,
    DISTANCE
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum BooleanOperation {
    UNION,
    SUBSTRACTION,
}

trait ObjectType {    
    fn dist(&self, x: f32, y: f32) -> f32;
    fn set_pos(&mut self, x: f32, y: f32);
    fn draw(&self);
    fn get_pos(&self) -> (f32, f32);
    fn get_color(&self) -> Color;
    fn get_operation(&self) -> BooleanOperation;
    fn get_size(&self) -> f32;
}

#[derive(Clone, Copy)]
struct Circle {
    x: f32,
    y: f32,
    radius: f32,
    color: Color,
    operation_type: BooleanOperation,
}

#[derive(Clone, Copy)]
struct Square {
    x: f32,
    y: f32,
    length: f32,
    color: Color,
    operation_type: BooleanOperation,
}

#[derive(Clone)]
struct Polygon {
    x: f32,
    y: f32,
    vertices: Vec<(f32, f32)>,
    scale: f32,
    color: Color,
    operation_type: BooleanOperation,
}

impl ObjectType for Circle {
    fn dist(&self, x: f32, y: f32) -> f32 {
        ((x - self.x).powi(2) + (y - self.y).powi(2)).sqrt() - self.radius
    }

    fn set_pos(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn draw(&self) {
        draw_circle(self.x, self.y, self.radius, self.color);
    }

    fn get_pos(&self) -> (f32, f32) {
        return (self.x, self.y);
    }

    fn get_color(&self) -> Color {
        self.color
    }

    fn get_operation(&self) -> BooleanOperation {
        self.operation_type
    }
    
    fn get_size(&self) -> f32 {
        2.0*PI*self.radius.powi(2)
    }
}

impl ObjectType for Square {
    fn dist(&self, x: f32, y: f32) -> f32 {
        let dx = (x - self.x).abs() - self.length / 2.0;
        let dy = (y - self.y).abs() - self.length / 2.0;
        dx.max(0.0).hypot(dy.max(0.0)) + dx.min(0.0).max(dy.min(0.0))
    }

    fn set_pos(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn draw(&self) {
        draw_rectangle(self.x-self.length/2.0, self.y-self.length/2.0, self.length, self.length, self.color);
    }

    fn get_pos(&self) -> (f32, f32) {
        return (self.x, self.y);
    }

    fn get_color(&self) -> Color {
        self.color
    }

    fn get_operation(&self) -> BooleanOperation {
        self.operation_type
    }
    
    fn get_size(&self) -> f32 {
        self.length * self.length
    }
}

impl ObjectType for Polygon {
    fn dist(&self, x: f32, y: f32) -> f32 {
        // ChatGPT
        let p = (x, y);

        let mut min_dist = f32::MAX;
        let n = self.vertices.len();

        let mut inside = false;

        for i in 0..n {
            let a = (self.vertices[i].0 * self.scale + self.x, self.vertices[i].1 * self.scale + self.y);
            let b = (self.vertices[(i + 1) % n].0 * self.scale + self.x, self.vertices[(i + 1) % n].1 * self.scale + self.y);
            min_dist = min_dist.min(util::dist_segment(p, a, b));

            let intersect = ((a.1 > p.1) != (b.1 > p.1))
                && (p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0);

            if intersect {
                inside = !inside;
            }
        }

        min_dist * if inside { -1.0 } else { 1.0 }
    }

    fn set_pos(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn draw(&self) {
        let mut last = (self.vertices[0].0 * self.scale, self.vertices[0].1 * self.scale);

        for i in 1..self.vertices.len() {
            let line = (self.vertices[i].0 * self.scale, self.vertices[i].1 * self.scale);

            draw_line(last.0 + self.x, last.1 + self.y, line.0 + self.x, line.1 + self.y, 1.0, self.color);
            
            last = line;
        }

        draw_line(last.0 + self.x, last.1 + self.y, self.vertices[0].0 + self.x, self.vertices[0].1 + self.y, 1.0, self.color);
    }

    fn get_pos(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_color(&self) -> Color {
        self.color
    }

    fn get_operation(&self) -> BooleanOperation {
        self.operation_type
    }

    fn get_size(&self) -> f32 {
        let mut sum = 0.0;

        for i in 0..self.vertices.len() {
            let (x0, y0) = (self.vertices[i].0 * self.scale, self.vertices[i].1 * self.scale);
            let (x1, y1) = (self.vertices[(i + 1) % self.vertices.len()].0 * self.scale, self.vertices[(i + 1) % self.vertices.len()].1 * self.scale);
            sum += x0 * y1 - x1 * y0;
        }

        2.0 * sum.abs()
    }
}

impl Polygon {
    fn new() -> Polygon 
    {
        Polygon {
            x: WIDTH/2.0,
            y: HEIGHT/2.0,
            vertices: vec![(0.0, 0.0), (1.0, 0.0), (0.5, -0.866)],
            scale: 50.0,
            color: RED,
            operation_type: BooleanOperation::UNION
        }
    }

    fn with_vertices(&mut self, vertices: Vec<(f32, f32)>) -> Polygon {
        self.vertices = vertices;
        self.clone()
    }
}

impl Circle {
    fn new() -> Circle {
        Circle {
            x: WIDTH/2.0,
            y: HEIGHT/2.0,
            radius: 50.0,
            color: WHITE,
            operation_type: BooleanOperation::UNION,
        }
    }
}

impl Square {
    fn new() -> Square {
        Square {
            x: WIDTH/2.0,
            y: HEIGHT/2.0,
            length: 25.0,
            color: WHITE,
            operation_type: BooleanOperation::UNION,
        }
    }
}

#[macroquad::main("Signed distance")]
async fn main() {
    request_new_screen_size(WIDTH, HEIGHT + 27.0);
    let mut image = Image::gen_image_color(
        WIDTH as u16,
        HEIGHT as u16,
        BLACK,
    );

    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    
    let triangle = Polygon::new();
    
    let circle = Circle{x: WIDTH/2.0, y: HEIGHT/2.0, radius: 50.0, color: RED, operation_type: BooleanOperation::UNION};
    let square = Square {x: 200.0, y: HEIGHT/2.0, length: 100.0, color: BLUE, operation_type: BooleanOperation::UNION};
    let mut objects: Vec<Box<dyn ObjectType>> = vec![Box::new(circle), Box::new(square), Box::new(triangle)];
    // let mut objects: Vec<Box<dyn ObjectType>> = vec![Box::new(triangle)];

    let mut display_mode = DisplayType::OUTPUT;

    let mut moving_object: Option<usize> = None;
    let mut moving_object_offset = (0.0, 0.0);

    let mut k = 100.0;
    let mut circle_dialogue = false;
    let mut square_dialogue = false;
    let mut polygon_dialogue = false;
    let mut new_circle = Circle::new();
    let mut new_square = Square::new();
    let mut new_polygon = Polygon::new();
    let mut new_vertices: Vec<(f32, f32)> = Vec::new();

    loop {
        if input::is_key_pressed(KeyCode::M) {
            match display_mode {
                DisplayType::OUTPUT => display_mode = DisplayType::TRUE,
                DisplayType::TRUE => display_mode = DisplayType::DISTANCE,
                DisplayType::DISTANCE => display_mode = DisplayType::OUTPUT,
            }
        }

        match display_mode {
            DisplayType::OUTPUT => { 
                for y in 0..HEIGHT as u32 {
                    for x in 0..WIDTH as u32 {
                        image.set_pixel(x, y, util::calc_color_output(x as f32, y as f32, &objects, k));
                    }
                }
        
                texture.update(&image);
        
                draw_texture_ex(
                    &texture,
                    0.0,
                    0.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(
                            WIDTH,
                            HEIGHT,
                        )),
                        ..Default::default()
                    },
                );
            },
            DisplayType::TRUE => {
                for object in &objects {
                    object.draw();
                }
            },
            DisplayType::DISTANCE => {
                for y in 0..HEIGHT as u32 {
                    for x in 0..WIDTH as u32 {
                        image.set_pixel(x, y, util::calc_color_distance(util::distance(x as f32, y as f32, &objects, k)));
                    }
                }
        
                texture.update(&image);
        
                draw_texture_ex(
                    &texture,
                    0.0,
                    0.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(
                            WIDTH,
                            HEIGHT,
                        )),
                        ..Default::default()
                    },
                );
            },
        }



        if input::is_mouse_button_pressed(MouseButton::Left) {
            let mouse_position = input::mouse_position();
            let mut found = false;

            for i in 0..objects.len() {
                let distance = objects[i].dist(mouse_position.0, mouse_position.1);
                if distance <= 0.0 {
                    moving_object = Some(i);
                    moving_object_offset = (mouse_position.0 - objects[i].get_pos().0, mouse_position.1 - objects[i].get_pos().1);
                    found = true;
                }
            }
            if !found {moving_object = None}
        }

        if input::is_mouse_button_down(MouseButton::Left) {
            match moving_object {
                None => {},
                Some(i) => {
                    objects.get_mut(i).unwrap().set_pos(
                        input::mouse_position().0 - moving_object_offset.0, 
                        input::mouse_position().1 - moving_object_offset.1
                    );
                }
            }
        }

        widgets::Window::new(hash!(), vec2(0., 0.), vec2(200., 200.))
            .label("User options")
            .ui(&mut *root_ui(), |ui| {
                ui.tree_node(hash!(), "New", |ui| {
                    ui.label(None, "Add new Object");
                    if ui.button(None, "Circle") {
                        circle_dialogue = true;
                    }
                    if ui.button(None, "Square") {
                        square_dialogue = true;
                    }
                    if ui.button(None, "Polygon") {
                        polygon_dialogue = true;
                    }

                    ui.separator();

                    ui.separator();
                });

                ui.tree_node(hash!(), "Parameters", |ui| {
                    let range0 = 0.1f32..300f32;
                    ui.slider(hash!(), "Smooth Factor", range0.clone(), &mut k);
                    if ui.button(None, "Destroy all") {
                        objects = Vec::new();
                    }
                    ui.label(None, format!("Current View mode: {:?}", display_mode).as_str());
                    ui.label(None, "Press M to change");
                });
            });

        if circle_dialogue {
            util::show_circle_dialog(&mut *root_ui(), &mut objects, &mut circle_dialogue, &mut new_circle);
        }
        if square_dialogue {
            util::show_square_dialog(&mut *root_ui(), &mut objects, &mut square_dialogue, &mut new_square);
        }
        if polygon_dialogue {
            util::show_polygon_dialog(&mut *root_ui(), &mut objects, &mut polygon_dialogue, &mut new_polygon, &mut new_vertices);
        }

        next_frame().await;
    }
}
