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
        }
    }

    /// Draw for simple format
    fn draw_simple(&self, point: ScreenPoint) {
        // Define mutable variables for coords
        let (mut x, mut y) = (point.x, point.y);

        // Define iterator
        let iterator = self.data[self.offset..].chunks_exact(3);

        for pix in iterator {
            // We get color and flag
            let color = u16::from_le_bytes([pix[0], pix[1]]);
            let flag = pix[2];

            // We draw the pixel
            if flag != 1u8 {
                let pixel = ScreenRect::new(x, y, 1, 1);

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

        for pix in iterator {
            // We get color and flag
            let color = u16::from_le_bytes([pix[0], pix[1]]);

            // We draw the pixel if it's not transparent
            if color != 1u16 {
                let pixel = ScreenRect::new(x, y, 1, 1);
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

}