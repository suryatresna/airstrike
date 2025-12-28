mod game;

pub use game::*;

// iOS entry point
#[bevy_main]
pub fn main() {
    game::run();
}
