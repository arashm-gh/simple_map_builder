mod engine;
use engine::*;
mod settings;
use settings::*;

fn main() {
    let mut engine = Engine::new();
    engine.run();
}
