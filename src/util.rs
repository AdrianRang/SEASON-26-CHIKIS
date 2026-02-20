use std::f32::consts::E;

use macroquad::ui::Ui;
use macroquad::prelude::*;
use macroquad::ui::{
    hash, widgets,
};

use crate::{BooleanOperation, ObjectType, Polygon, Square};

pub fn distance(x: f32, y: f32, objects: &Vec<Box<dyn ObjectType>>, k: f32) -> f32 {
    objects.iter().fold(f32::INFINITY, |acc, obj| {
        match obj.get_operation() {
            BooleanOperation::UNION => {
                smooth_min(acc, obj.dist(x, y), k)
            },
            BooleanOperation::SUBSTRACTION => {
                // acc.max(-obj.dist(x, y))
                smooth_max(acc, -obj.dist(x, y), k)
            },
        }
        // min(acc, obj.dist(x, y))
    })
}


// ChatGPT
pub fn dist_segment(pos: (f32, f32), line_start: (f32, f32), line_end: (f32, f32)) -> f32 {
    let pa = (pos.0 - line_start.0, pos.1 - line_start.1);
    let ba = (line_end.0 - line_start.0, line_end.1 - line_start.1);

    let h = ((pa.0 * ba.0 + pa.1 * ba.1) / (ba.0 * ba.0 + ba.1 * ba.1))
        .clamp(0.0, 1.0);

    let dx = pa.0 - ba.0 * h;
    let dy = pa.1 - ba.1 * h;

    (dx * dx + dy * dy).sqrt()
}

pub fn smooth_min(dist1: f32, dist2: f32, k: f32) -> f32 {
    let h = (k - dist1 - dist2).max(0.0) / k;
    dist1.min(dist2) - h*h*h*k/6.0
}

pub fn smooth_max(dist1: f32, dist2: f32, k: f32) -> f32 {
    -smooth_min(-dist1, -dist2, k)
}

pub fn _min(a: f32, b: f32) -> f32 {
    a.min(b)
}

pub fn calc_color_distance(val: f32) -> Color {
    if val.abs() < 0.5 {
        WHITE
    } else {
        let s = 200.0;
        // let scaled_val = (val.signum() * (val.signum() * val/s + 1.0).ln() * 7.0).floor() / 5.0 + 0.1;
        let scaled_val = ((val / s) * 14.0).floor() / 14.0;
        Color { 
            r: scaled_val.abs(),
            g: scaled_val,
            b: scaled_val,
            a: 1.0
        }
    }
}

pub fn calc_color_output(x: f32, y: f32, objects: &Vec<Box<dyn ObjectType>>, k: f32) -> Color {
    if distance(x, y, objects, k) <= 0.0 {
        let mut weighted_color = Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
        let mut weight_sum = 0.0;

        for obj in objects {
            if obj.get_operation() == BooleanOperation::SUBSTRACTION {continue;}
            // if obj.dist(x, y) <= 0.0 {weight = 1.0}
            // else {
            //     // weight = obj.get_size() / (obj.dist(x, y)*2.0).powf(6.0-k/80.0).abs();
            //     // weight = 1.0 / (obj.dist(x, y)*2.0).powf(6.0-k/80.0).abs();
            //     weight = 1.0 / (0.05*obj.dist(x, y) + 1.0);
            // }
            // weight = -((obj.dist(x, y)/(k*1.0)) - 1.0).max(-1.0);

            // ... Many iterations later
            // I try to keep weight within 0 and 1. Was doing that with 1/(x+1) min 1 but in the transition between negative and positive you get a sharp angle at x=0 and therefore weird color changes inside each shape
            // Inside each shape the weight should be 1, or really close to 1.
            // Finally I ended on a modified version of the sigmoid function.
            let col_k = k*obj.get_size()/80000.0;
            let weight = -1.0 / (1.0 + E.powf(-(obj.dist(x, y) - col_k)/col_k)) + 1.0;

            let color = obj.get_color();
            
            weighted_color.r += color.r * weight;
            weighted_color.g += color.g * weight;
            weighted_color.b += color.b * weight;
            weight_sum += weight;
        }

        if weight_sum > 0.0 {
            weighted_color.r /= weight_sum;
            weighted_color.g /= weight_sum;
            weighted_color.b /= weight_sum;
        }

        weighted_color
    } else {
        BLACK
    }
}


pub fn show_circle_dialog(ui: &mut Ui, objects: &mut Vec<Box<dyn ObjectType>>, show: &mut bool, circle: &mut crate::Circle) {
    widgets::Window::new(hash!(), vec2(10., 20.), vec2(180., 160.))
    .label("Create Circle")
    .ui(ui, |ui| {
        ui.slider(hash!(), "Radius", 0f32..100f32, &mut circle.radius);
        if ui.button(None, format!("{:?}", circle.operation_type)) {
            match circle.operation_type {
                BooleanOperation::UNION => circle.operation_type = BooleanOperation::SUBSTRACTION,
                BooleanOperation::SUBSTRACTION => circle.operation_type = BooleanOperation::UNION,
            }
        }
        ui.slider(hash!(), "Red", 0f32..1f32, &mut circle.color.r);
        ui.slider(hash!(), "Green", 0f32..1f32, &mut circle.color.g);
        ui.slider(hash!(), "Blue", 0f32..1f32, &mut circle.color.b);

        if ui.button(None, "Create") {
            println!("NEEWW");
            objects.push(Box::new(circle.clone()));
            *show = false;
        }
        if ui.button(None, "Cancel") {
            *show = false;
        }
    });
}

pub fn show_square_dialog(ui: &mut Ui, objects: &mut Vec<Box<dyn ObjectType>>, show: &mut bool, square: &mut Square) {
    widgets::Window::new(hash!(), vec2(10.,20.), vec2(180., 160.))
    .label("Create Square")
    .ui(ui, |ui| {
        ui.slider(hash!(), "Length", 0f32..200f32, &mut square.length);
        if ui.button(None, format!("{:?}", square.operation_type)) {
            match square.operation_type {
                BooleanOperation::UNION => square.operation_type = BooleanOperation::SUBSTRACTION,
                BooleanOperation::SUBSTRACTION => square.operation_type = BooleanOperation::UNION,
            }
        }
        ui.slider(hash!(), "Red", 0f32..1f32, &mut square.color.r);
        ui.slider(hash!(), "Green", 0f32..1f32, &mut square.color.g);
        ui.slider(hash!(), "Blue", 0f32..1f32, &mut square.color.b);

        if ui.button(None, "Create") {
            objects.push(Box::new(square.clone()));
            *show = false;
        }
        if ui.button(None, "Cancel") {
            *show = false;
        }
    });
}

pub fn show_polygon_dialog(ui: &mut Ui, objects: &mut Vec<Box<dyn ObjectType>>, show: &mut bool, polygon: &mut Polygon, vertices: &mut Vec<(f32, f32)>) {
    widgets::Window::new(hash!(), vec2(10., 20.), vec2(200., 200.))
        .label("New Polygon")
        .ui(ui, |ui| {
            ui.texture(Texture2D::empty(), 150.0, 200.0);
            ui.slider(hash!(), "Red", 0f32..1f32, &mut polygon.color.r);
            ui.slider(hash!(), "Green", 0f32..1f32, &mut polygon.color.g);
            ui.slider(hash!(), "Blue", 0f32..1f32, &mut polygon.color.b);
            if ui.button(None, "Create") {
                objects.push(Box::new(polygon.with_vertices(vertices.clone())));
                *show = false;
            }
            if ui.button(None, "Cancel") {
                *show = false;
            }
        });
}