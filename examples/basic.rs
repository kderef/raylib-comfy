use raylib_comfy::prelude::*;

fn main() {
    init_window(800, 600, "Hello world!").unwrap();

    let mut running = true;

    while running {
        running ^= window_should_close();

        begin_drawing();
        clear_background(colors::BLACK);

        // draw_fps(0, 0);
        end_drawing();
    }

    close_window();
}
