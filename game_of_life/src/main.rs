use macroquad::prelude::*;
use rayon::prelude::*;
use std::thread;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum CellState {
    Alive,
    Dead,
}

struct Config {
    width: usize,
    height: usize,
    fps: u32,
}

fn next_cellstate(cells: &[CellState], x: i32, y: i32, config: &Config) -> CellState {
    let mut neighbors_count = 0;

    for j in -1i32..=1 {
        for i in -1i32..=1 {
            // don't die while going OOR
            if y + j < 0i32
                || y + j >= config.height as i32
                || x + i < 0
                || x + i >= config.width as i32
            {
                continue;
            }
            if i == 0i32 && j == 0i32 {
                // don't count itself
                continue;
            }
            let neighbor = cells[(y + j) as usize * config.width + (x + i) as usize];
            if neighbor == CellState::Alive {
                neighbors_count += 1;
            }
        }
    } // after inner loop

    let current_cell = cells[y as usize * config.width + x as usize];
    let next_cellstate = match (current_cell, neighbors_count) {
        (CellState::Alive, x) if x < 2 => CellState::Dead,
        (CellState::Alive, 2) | (CellState::Alive, 3) => CellState::Alive,
        (CellState::Alive, x) if x > 3 => CellState::Dead,
        (CellState::Dead, 3) => CellState::Alive,
        (otherwise, _) => otherwise,
    };
    return next_cellstate;
}

#[macroquad::main("Life")]
async fn main() {
    let config = Config {
        width: screen_width() as usize,
        height: screen_width() as usize,
        fps: 60u32,
    };

    let mut cells = vec![CellState::Dead; config.width * config.height];
    let mut buffer = vec![CellState::Dead; config.width * config.height];

    match thread::available_parallelism() {
        Ok(cores) => println!("Available parallelism (logical cores): {}", cores),
        Err(e) => eprintln!("Failed to get core count: {}", e),
    }

    let mut image = Image::gen_image_color(config.width as u16, config.height as u16, WHITE);

    for cell in cells.iter_mut() {
        if rand::gen_range(0, 5) == 0 {
            *cell = CellState::Alive;
        }
    }
    let texture = Texture2D::from_image(&image);

    loop {
        clear_background(WHITE);

        buffer
            .par_chunks_mut(config.width as usize)
            .enumerate() // gives us the row index (y)
            .for_each(|(y, row_slice)| {
                for x in 0..config.width as i32 {
                    // row_slice is only 'width' long, so we just index by x
                    row_slice[x as usize] = next_cellstate(&cells, x, y as i32, &config);
                }
            });

        for i in 0..buffer.len() {
            cells[i] = buffer[i];
            image.set_pixel(
                (i % config.width) as u32,
                (i / config.width) as u32,
                match buffer[i as usize] {
                    CellState::Alive => BLACK,
                    CellState::Dead => WHITE,
                },
            );
        }

        texture.update(&image);
        draw_texture(&texture, 0f32, 0f32, WHITE);
        let fps = get_fps();
        draw_text(&format!("FPS: {}", fps), 20.0, 20.0, 30.0, GREEN);
        next_frame().await
    }
}
