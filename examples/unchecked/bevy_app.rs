use bevy::prelude::*;

fn hello_world() {
    println!("hello world!"); // a system: a plain function that bevy runs every frame
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins) // window, rendering, input, audio...
        .add_systems(Update, hello_world)
        .run();
}
