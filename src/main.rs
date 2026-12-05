#![cfg_attr(target_os = "none", no_std)]
#![no_main]

#[macro_use]
mod nadk;

use crate::nadk::display::{Color565, SCREEN_RECT, push_rect_uniform, wait_for_vblank};
use crate::nadk::keyboard::{Key, KeyboardState, wait_until_pressed};
use crate::nadk::utils::wait_ok_released;

// The app name must be a C string and the app name size must include the end line NULL character
configure_app!(b"SampleApp\0", 10, "../target/icon.nwi", 745);

// Setup the heap allocator if you need one
setup_allocator!();

#[unsafe(no_mangle)]
fn main() {
    // You must call setup_allocator!() before
    init_heap!();
    wait_ok_released();

    // -------------------- Your code here -------------------------------

    // Keyboard state from the previous frame, used to compute just-pressed keys.
    let mut prev = KeyboardState::scan();

    // Set the background
    push_rect_uniform(SCREEN_RECT, Color565::from_rgb888(255, 255, 255));

    loop {
        // Scan the current keyboard state.
        let now = KeyboardState::scan();
        let just = now.get_just_pressed(prev);

        if just.key_down(Key::One){
            push_rect_uniform(SCREEN_RECT, Color565::from_rgb888(255, 0, 0));
        }

        if just.key_down(Key::Two){
            push_rect_uniform(SCREEN_RECT, Color565::from_rgb888(0, 255, 0));
        }

        if just.key_down(Key::Three){
            push_rect_uniform(SCREEN_RECT, Color565::from_rgb888(0, 0, 255));
        }

        if just.key_down(Key::Ok){
            break;
        }

        wait_for_vblank();
        // Save the current keyboard state for just-pressed detection next frame.
        prev = now;
    }

    wait_until_pressed(Key::Ok);
}