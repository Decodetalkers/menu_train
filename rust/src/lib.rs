use godot::prelude::*;

mod chunk;
mod main_scene;
mod player;
mod settings;
mod splash;
mod world;

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}
