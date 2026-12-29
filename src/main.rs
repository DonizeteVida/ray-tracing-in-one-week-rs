use sdl3::{event::Event, keyboard::Keycode, pixels::Color};

fn main() -> anyhow::Result<()> {
    let sdl_context = sdl3::init()?;
    let video = sdl_context.video()?;

    let window = video
        .window("RayTracingInOneWeek", 800, 600)
        .resizable()
        .position_centered()
        .build()?;

    let mut canvas = window.into_canvas();
    canvas.set_logical_size(
        320,
        240,
        sdl3::sys::render::SDL_RendererLogicalPresentation::STRETCH,
    )?;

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
        canvas.set_draw_color(Color::RGB(0, 64, 255));
        canvas.clear();
        canvas.present();
    }
    Ok(())
}
