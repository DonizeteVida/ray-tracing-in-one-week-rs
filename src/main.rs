use sdl3::{event::Event, keyboard::Keycode, pixels::PixelFormat, rect::Rect};

const WIDTH: usize = 320;
const HEIGHT: usize = 240;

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

    let texture_creator = canvas.texture_creator();
    let mut texture = texture_creator.create_texture_streaming(
        PixelFormat::RGBA32,
        WIDTH as u32,
        HEIGHT as u32,
    )?;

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

        texture.with_lock(texture_rect, |buffer, pitch| {
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    let offset = y * pitch + x * 4;

                    buffer[offset] = (x * 255 / (WIDTH - 1)) as u8;
                    buffer[offset + 1] = (y * 255 / (HEIGHT - 1)) as u8;
                    buffer[offset + 2] = 0;
                    buffer[offset + 3] = 255;
                }
            }
        })?;

        canvas.copy(&texture, None, texture_rect)?;
        canvas.present();
    }
    Ok(())
}
