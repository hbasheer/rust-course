use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color};
use ggez::{Context, ContextBuilder, GameResult};

struct MyGame {
    frames: u64,
}

impl EventHandler for MyGame {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        self.frames += 1; // game logic, called at a steady rate
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let canvas = graphics::Canvas::from_frame(ctx, Color::WHITE);
        canvas.finish(ctx)
    }
}

fn main() {
    let (ctx, event_loop) = ContextBuilder::new("my_game", "Cool Game Author").build().expect("could not create ggez context");
    event::run(ctx, event_loop, MyGame { frames: 0 });
}
