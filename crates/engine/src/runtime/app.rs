use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{KeyEvent, WindowEvent},
    event_loop::EventLoop,
    keyboard::PhysicalKey,
    window::Window,
};

use crate::{
    error::Result,
    runtime::{config::Config, harness::cli_args::EngineCliArgs, state::state::State},
};

pub fn run(args: EngineCliArgs, config: Config) -> Result<()> {
    log::info!(
        "{}:\n{:#?}\n{:#?}",
        std::any::type_name_of_val(&run),
        args,
        config
    );

    let event_loop = EventLoop::with_user_event().build()?;
    {
        let mut app = App::new(args, config);
        event_loop.run_app(&mut app)?;
    }

    Ok(())
}

struct App {
    args: EngineCliArgs,
    config: Config,
    state: Option<State>,
}

impl App {
    pub fn new(args: EngineCliArgs, config: Config) -> Self {
        Self {
            args,
            config,
            state: None,
        }
    }
}

impl ApplicationHandler<State> for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let mut inner = || -> Result<()> {
            let window_size = PhysicalSize::new(self.config.width, self.config.height);
            let window_attributes = Window::default_attributes()
                .with_title(self.config.title.clone())
                .with_inner_size(window_size);
            let window = Arc::new(event_loop.create_window(window_attributes)?);
            {
                self.state = Some(pollster::block_on(State::new(window))?);
            }

            Ok(())
        };

        if let Err(e) = inner() {
            log::error!("{}", e);
        }
    }

    fn user_event(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop, event: State) {
        self.state = Some(event)
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let state = match &mut self.state {
            Some(value) => value,
            None => return,
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => state.resize(size.width, size.height),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: key_state,
                        ..
                    },
                ..
            } => state.handle_key(event_loop, code, key_state.is_pressed()),
            WindowEvent::RedrawRequested => {
                state.update();
                match state.render() {
                    Ok(_) => {}
                    Err(e) => {
                        // Log the error and exit gracefully
                        log::error!("{e}");
                        event_loop.exit();
                    }
                }
            }
            _ => {}
        }
    }
}
