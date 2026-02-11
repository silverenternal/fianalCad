//! Canvas for rendering CAD drawings
//!
//! Provides a surface for drawing entities with different styles

use crate::core::entities::{Entity, Point, Line, Circle};
use crate::renderer::style::RenderStyle;
use image::{ImageBuffer, Rgb, RgbImage};
use std::path::Path;

pub struct Canvas {
    width: u32,
    height: u32,
    image: RgbImage,
    background_color: Rgb<u8>,
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Self {
        let background_color = Rgb([255, 255, 255]); // White background
        let image = ImageBuffer::from_pixel(width, height, background_color);

        Self {
            width,
            height,
            image,
            background_color,
        }
    }

    /// Draw an entity on the canvas with the specified style
    pub fn draw_entity(&mut self, entity: &dyn Entity, style: &RenderStyle) {
        match entity.as_any().downcast_ref::<Point>() {
            Some(point) => self.draw_point(point, style),
            None => match entity.as_any().downcast_ref::<Line>() {
                Some(line) => self.draw_line(line, style),
                None => match entity.as_any().downcast_ref::<Circle>() {
                    Some(circle) => self.draw_circle(circle, style),
                    None => {
                        // Unknown entity type, skip drawing
                    }
                }
            }
        }
    }

    /// Draw a point on the canvas
    fn draw_point(&mut self, point: &Point, style: &RenderStyle) {
        // Convert world coordinates to image coordinates
        let x = point.position().x as i32;
        let y = point.position().y as i32;

        // Simple point drawing - just draw a small circle
        self.draw_filled_circle(x as f64, y as f64, 2.0, style.color);
    }

    /// Draw a line on the canvas
    fn draw_line(&mut self, line: &Line, style: &RenderStyle) {
        let x1 = line.start().x;
        let y1 = line.start().y;
        let x2 = line.end().x;
        let y2 = line.end().y;

        self.draw_line_bresenham(x1 as i32, y1 as i32, x2 as i32, y2 as i32, style.color);
    }

    /// Draw a circle on the canvas
    fn draw_circle(&mut self, circle: &Circle, style: &RenderStyle) {
        let cx = circle.center().x;
        let cy = circle.center().y;
        let radius = circle.radius();

        self.draw_circle_outline(cx, cy, radius, style.color);
    }

    /// Draw a line using Bresenham's algorithm
    fn draw_line_bresenham(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb<u8>) {
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;

        let mut x = x0;
        let mut y = y0;

        loop {
            if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
                self.image.put_pixel(x as u32, y as u32, color);
            }

            if x == x1 && y == y1 {
                break;
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Draw a circle outline
    fn draw_circle_outline(&mut self, cx: f64, cy: f64, radius: f64, color: Rgb<u8>) {
        let mut x = 0.0;
        let mut y = radius;
        let mut d = 3.0 - 2.0 * radius;

        // Plot initial points
        self.plot_circle_points(cx, cy, x, y, color);

        while y >= x {
            x += 1.0;
            if d > 0.0 {
                y -= 1.0;
                d = d + 4.0 * (x - y) + 10.0;
            } else {
                d = d + 4.0 * x + 6.0;
            }
            self.plot_circle_points(cx, cy, x, y, color);
        }
    }

    /// Helper function to plot symmetrical circle points
    fn plot_circle_points(&mut self, cx: f64, cy: f64, x: f64, y: f64, color: Rgb<u8>) {
        self.plot_pixel_safe((cx + x) as i32, (cy + y) as i32, color);
        self.plot_pixel_safe((cx - x) as i32, (cy + y) as i32, color);
        self.plot_pixel_safe((cx + x) as i32, (cy - y) as i32, color);
        self.plot_pixel_safe((cx - x) as i32, (cy - y) as i32, color);
        self.plot_pixel_safe((cx + y) as i32, (cy + x) as i32, color);
        self.plot_pixel_safe((cx - y) as i32, (cy + x) as i32, color);
        self.plot_pixel_safe((cx + y) as i32, (cy - x) as i32, color);
        self.plot_pixel_safe((cx - y) as i32, (cy - x) as i32, color);
    }

    /// Draw a filled circle
    fn draw_filled_circle(&mut self, cx: f64, cy: f64, radius: f64, color: Rgb<u8>) {
        let radius_squared = radius * radius;

        for y in ((cy - radius) as i32)..=((cy + radius) as i32) {
            for x in ((cx - radius) as i32)..=((cx + radius) as i32) {
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;

                if dx*dx + dy*dy <= radius_squared {
                    self.plot_pixel_safe(x, y, color);
                }
            }
        }
    }

    /// Safely plot a pixel within canvas bounds
    fn plot_pixel_safe(&mut self, x: i32, y: i32, color: Rgb<u8>) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            self.image.put_pixel(x as u32, y as u32, color);
        }
    }

    /// Clear the canvas with the background color
    pub fn clear(&mut self) {
        self.image = ImageBuffer::from_pixel(self.width, self.height, self.background_color);
    }

    /// Set the background color
    pub fn set_background_color(&mut self, color: (u8, u8, u8)) {
        self.background_color = Rgb([color.0, color.1, color.2]);
        self.clear(); // Clear the canvas with the new background color
    }

    /// Get canvas dimensions
    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Save the canvas to a file
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), image::ImageError> {
        self.image.save(path)
    }

    /// Get a reference to the underlying image
    pub fn image(&self) -> &RgbImage {
        &self.image
    }

    /// Get a mutable reference to the underlying image
    pub fn image_mut(&mut self) -> &mut RgbImage {
        &mut self.image
    }
}