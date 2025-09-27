use std::{
    fs::File,
    io::{BufWriter, Write},
};

use nalgebra::Vector3;

mod color;

const IMAGE_WIDTH: u16 = 256;
const IMAGE_HEIGHT: u16 = 256;

fn main() {
    env_logger::init();

    let file = File::create("image.ppm").unwrap();
    let mut writer = BufWriter::new(file);

    writeln!(&mut writer, "P3").unwrap();
    writeln!(&mut writer, "{} {}", IMAGE_WIDTH, IMAGE_HEIGHT).unwrap();
    writeln!(&mut writer, "255").unwrap();

    for j in 0..IMAGE_HEIGHT {
        log::info!("Scanlines remaining: {}", IMAGE_HEIGHT - j);

        for i in 0..IMAGE_WIDTH {
            let r = i as f32 / (IMAGE_WIDTH - 1) as f32;
            let g = j as f32 / (IMAGE_HEIGHT - 1) as f32;
            let b: f32 = 0.0;

            let pixel_color = Vector3::new(r, g, b);
            color::write_color(&mut writer, pixel_color).unwrap();
        }
    }

    log::info!("Done");
}
