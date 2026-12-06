use crate::nadk::display::{Color565, ScreenPoint, ScreenRect, push_rect, push_rect_uniform, SCREEN_WIDTH, SCREEN_HEIGHT};
use crate::nadk::display;
use crate::nadk::time::wait_milliseconds;

#[cfg(target_os = "none")]
use alloc::vec::Vec;

#[repr(u16)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NumImageFormat {
    Simple = 0,
    Simple2 = 1,
    SimpleWithoutAlpha = 2,
    PrototypeRow = 3,
    CompressedRow = 4,
}

/// Struct who manage images
pub struct Image<'a> {
    format: NumImageFormat,
    width: u16,
    height: u16,
    data: &'a [u8],
    offset: usize,
}

impl Image <'_>{
    pub const fn new(data: &'static [u8]) -> Self {
        // Extract format and size
        let format = u16::from_le_bytes([
            data[0],
            data[1],
        ]); 
        let width = u16::from_le_bytes([
            data[2],
            data[3],
        ]); 
        let height = u16::from_le_bytes([
            data[4],
            data[5],
        ]);

        let format_enum: NumImageFormat = match format {
            0 => NumImageFormat::Simple,
            1 => NumImageFormat::Simple2,
            2 => NumImageFormat::SimpleWithoutAlpha,
            3 => NumImageFormat::PrototypeRow,
            4 => NumImageFormat::CompressedRow,
            _ => panic!("Unsupported format"),
        };

        Self {
            format: format_enum,
            width,
            height,
            data,
            offset: 6,
        }
    }

    pub fn draw(&self, point: ScreenPoint) {
        match self.format {
            NumImageFormat::Simple => self.draw_simple(point),
            NumImageFormat::Simple2 => self.draw_simple2(point),
            NumImageFormat::SimpleWithoutAlpha => self.draw_simple_noalpha(point),
            NumImageFormat::PrototypeRow => self.draw_prototype_row(point),
            NumImageFormat::CompressedRow => self.draw_compressed_row(point),
        }
    }

    /// Draw for simple format
    fn draw_simple(&self, point: ScreenPoint) {
        // Define mutable variables for coords
        let (mut x, mut y) = (point.x, point.y);

        // Define iterator
        let iterator = self.data[self.offset..].chunks_exact(3);

        let mut color: u16;
        let mut pixel: ScreenRect;

        for pix in iterator {
            // We get color and flag
            color = u16::from_le_bytes([pix[0], pix[1]]);
            let flag = pix[2];

            // We draw the pixel
            if flag != 1u8 {
                pixel = ScreenRect::new(x, y, 1, 1);

                push_rect_uniform(pixel, Color565::from_u16(color));
            }

            // We update coords and we check values
            x += 1;
            if x >= self.width + point.x {
                x = point.x;
                y += 1;
            }

            if x > display::SCREEN_WIDTH || y > display::SCREEN_HEIGHT {
                break;
            }
        }
    }

    fn draw_simple2(&self, point: ScreenPoint) {
        // Define mutable variables for coords
        let (mut x, mut y) = (point.x, point.y);

        // Define iterator
        let iterator = self.data[self.offset..].chunks_exact(2);
        let mut color: u16;
        let mut pixel: ScreenRect;

        for pix in iterator {
            // We get color and flag
            color = u16::from_le_bytes([pix[0], pix[1]]);

            // We draw the pixel if it's not transparent
            if color != 1u16 {
                pixel = ScreenRect::new(x, y, 1, 1);
                push_rect_uniform(pixel, Color565::from_u16(color));
            }

            // We update coords and we check values
            x += 1;
            if x >= self.width + point.x {
                x = point.x;
                y += 1;
            }

            if x >= display::SCREEN_WIDTH || y >= display::SCREEN_HEIGHT {
                break;
            }
        }
    }

    fn draw_simple_noalpha(&self, point: ScreenPoint) {
        // Define mutable variables for coords
        let (mut x, mut y) = (point.x, point.y);

        // Define iterator
        let iterator = self.data[self.offset..].chunks_exact(2);
        let colors: Vec<Color565> = iterator.map(|pixel| {
            Color565::from_u16(u16::from_le_bytes([pixel[0], pixel[1]]))
        }).collect();

        let mut width = self.width;
        let mut height = self.height;

        // The image must be in the screen
        if point.x + self.width > SCREEN_WIDTH {
            width = SCREEN_WIDTH - point.x
        }
        if point.y + self.height > SCREEN_HEIGHT {
            height = SCREEN_HEIGHT - point.y
        }

        let rect = ScreenRect { 
            x: point.x, 
            y: point.y, 
            width: width, 
            height: height
        };

        push_rect(rect, colors.as_slice());
    }

    fn draw_prototype_row(&self, point: ScreenPoint) {
        // Define variables for coords
        let (px, py) = (point.x, point.y);

        // Define iterator
        let iterator = self.data[self.offset..].chunks_exact(10);

        // Set rect's data
        let mut color: Color565;
        let mut x: u16;
        let mut y: u16;
        let mut width: u16;
        let mut height: u16;
        let mut r: ScreenRect;

        let mut finish = false;

        for rect in iterator {
            // Get rect's data
            x = u16::from_le_bytes([rect[0], rect[1]]);
            y = u16::from_le_bytes([rect[2], rect[3]]);
            width = u16::from_le_bytes([rect[4], rect[5]]);
            height = u16::from_le_bytes([rect[6], rect[7]]);
            color = Color565::from_u16(u16::from_le_bytes([rect[8], rect[9]]));

            // Set the correct coordinates depending of the point
            x += px;
            y += py;

            // Check if the rectangle isn't out of screen
            if x >= display::SCREEN_WIDTH || y >= display::SCREEN_HEIGHT {
                break
            }

            if x + width > display::SCREEN_WIDTH {
                width = display::SCREEN_WIDTH - x;
            }
            if y + height > display::SCREEN_HEIGHT {
                height = display::SCREEN_HEIGHT - y;
                finish = true;
            }

            // Create and draw the rectangle
            r = ScreenRect { 
                x: x, 
                y: y, 
                width: width, 
                height: height 
            };

            push_rect_uniform(r, color);

            if finish {
                break;
            }
        }
    }

    fn draw_compressed_row(&self, point: ScreenPoint) {
        // Define variables for coords
        let (px, py) = (point.x, point.y);

        // Define iterator
        let iterator = self.data[self.offset..].chunks_exact(7);

        // Set rect's data
        let mut color: Color565;
        let mut x: u16;
        let mut y: u16;
        let mut width: u16;
        let mut height: u16;
        let mut r: ScreenRect;

        let mut x2: u8;
        let mut width2: u8;

        let mut finish = false;

        for rect in iterator {
            // Get rect's data
            y = u16::from_le_bytes([rect[0], 0]);
            height = u16::from_le_bytes([rect[1], 0]);
            color = Color565::from_u16(u16::from_le_bytes([rect[5], rect[6]]));

            x2 = rect[4] >> 7;
            width2 = rect[4] >> 6 & 0b1;

            x = u16::from_le_bytes([rect[2], x2]);
            width = u16::from_le_bytes([rect[3], width2]);

            // Set the correct coordinates depending of the point
            x += px;
            y += py;

            // Check if the rectangle isn't out of screen
            if x >= display::SCREEN_WIDTH || y >= display::SCREEN_HEIGHT {
                break
            }

            if x + width > display::SCREEN_WIDTH {
                width = display::SCREEN_WIDTH - x;
            }
            if y + height > display::SCREEN_HEIGHT {
                height = display::SCREEN_HEIGHT - y;
                finish = true;
            }

            // Create and draw the rectangle
            r = ScreenRect { 
                x: x, 
                y: y, 
                width: width, 
                height: height 
            };

            push_rect_uniform(r, color);

            if finish {
                break;
            }
        }
    }

}