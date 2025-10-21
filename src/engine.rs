use super::{FPS, WINDOW_HEIGHT, WINDOW_WIDTH};
use raylib::prelude::*;

pub enum EngineState {
    View,
    Place,
    Quit,
    Layer(u8),
}

pub struct Engine {
    pub running: bool,
    pub es: EngineState,
    pub rl: RaylibHandle,
    pub main_thread: RaylibThread,
}

impl Engine {
    pub fn new() -> Self {
        let (mut rl, thread) = raylib::init()
            .size(WINDOW_HEIGHT, WINDOW_WIDTH)
            .title("Simple Map Builder")
            .build();
        rl.set_target_fps(FPS);
        Engine {
            running: true,
            es: EngineState::Place,
            rl: rl,
            main_thread: thread,
        }
    }

    pub fn run(&mut self) {
        self.init();
        while self.running {
            // input
            // update
            self.update();
            // draw
        }
    }

    pub fn init(&mut self) {
        println!("Successfully Initialized");
        self.es = EngineState::Quit;
    }

    pub fn update(&mut self) {
        match self.es {
            EngineState::Quit => self.running = false,
            _ => {}
        }
    }
}
