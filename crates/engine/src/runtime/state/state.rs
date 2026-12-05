use std::sync::Arc;

use winit::{event_loop::ActiveEventLoop, keyboard::KeyCode, window::Window};

use crate::{error::Result, runtime::state::wgpu_state::WgpuState};

pub struct State {
    wgpu_state: WgpuState,
}

impl State {
    pub async fn new(window: Arc<Window>) -> Result<Self> {
        Ok(Self {
            wgpu_state: WgpuState::new(window).await?,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.wgpu_state.resize(width, height);
    }

    pub fn render(&mut self) -> Result<()> {
        self.wgpu_state.render()?;

        Ok(())
    }

    pub fn update(&mut self) {}

    pub fn handle_key(&self, event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Escape, true) => event_loop.exit(),
            _ => {}
        }
    }
}
