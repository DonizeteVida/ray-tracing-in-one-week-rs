use sdl3::{event::Event, keyboard::Keycode, pixels::PixelFormat, rect::Rect};

const WIDTH: u32 = 320;
const HEIGHT: u32 = 240;

fn main() -> anyhow::Result<()> {
    let sdl_context = sdl3::init()?;
    let video = sdl_context.video()?;

    let window = video
        .window("RayTracingInOneWeek", WIDTH as u32, HEIGHT as u32)
        .resizable()
        .position_centered()
        .build()?;

    let mut canvas = window.into_canvas();
    canvas.set_logical_size(
        WIDTH as u32,
        HEIGHT as u32,
        sdl3::sys::render::SDL_RendererLogicalPresentation::STRETCH,
    )?;

    let pixel_format = PixelFormat::RGBA32;
    let bytes_per_pixel = pixel_format.bytes_per_pixel();
    let mut buffer = vec![0; WIDTH as usize * HEIGHT as usize * bytes_per_pixel];
    let texture_creator = canvas.texture_creator();
    let mut texture = texture_creator.create_texture_streaming(pixel_format, WIDTH, HEIGHT)?;
    let texture_rect = Rect::new(0, 0, texture.width(), texture.height());

    let mut event_pump = sdl_context.event_pump()?;

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                _ => {}
            }
        }

        for y in 0..HEIGHT as usize {
            for x in 0..WIDTH as usize {
                let offset = (y * WIDTH as usize + x) * bytes_per_pixel;

                buffer[offset] = (x * 255 / (WIDTH as usize - 1)) as u8;
                buffer[offset + 1] = (y * 255 / (HEIGHT as usize - 1)) as u8;
                buffer[offset + 2] = 0;
                buffer[offset + 3] = 255;
            }
        }

        texture.update(texture_rect, &buffer, WIDTH as usize * bytes_per_pixel)?;
        canvas.copy(&texture, None, texture_rect)?;
        canvas.present();
    }
    Ok(())
}
