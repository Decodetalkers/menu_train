use godot::classes::CharacterBody3D;
use godot::classes::ICharacterBody3D;
use godot::classes::Input;
use godot::classes::InputEvent;
use godot::classes::InputEventMouseMotion;
use godot::classes::ProjectSettings;
//use godot::classes::RayCast3D;
use godot::classes::TextureRect;
use godot::classes::input::MouseMode;
use godot::prelude::*;

use crate::chunk::calculate_block_uvs;

const MOVEMENT_SPEED_GROUND: f32 = 0.6;
const MOVEMENT_FRICTION_GROUND: f32 = 0.9;
const MOVEMENT_SPEED_ARE: f32 = 0.11;
const MOVEMENT_FRICTION_ARE: f32 = 0.98;

#[derive(GodotClass)]
#[class(base=CharacterBody3D)]
struct Player {
    base: Base<CharacterBody3D>,
    mouse_mention: Vector2,
    gravity: f32,
    selected_block: i32,
}

fn wrapi(mut selected_block: i32, start: i32, end: i32) -> i32 {
    if selected_block > end {
        selected_block = start;
    } else if selected_block < start {
        selected_block = end;
    }
    selected_block
}

#[godot_api]
impl ICharacterBody3D for Player {
    fn init(base: Base<CharacterBody3D>) -> Self {
        let gravity: f32 = ProjectSettings::singleton()
            .get_setting("physics/3d/default_gravity")
            .to();
        Self {
            gravity,
            base,
            mouse_mention: Vector2::ZERO,
            selected_block: 6,
        }
    }
    fn ready(&mut self) {
        let mut input = Input::singleton();
        input.set_mouse_mode(MouseMode::CAPTURED);
    }
    fn input(&mut self, event: Gd<InputEvent>) {
        if let Ok(event) = event.try_cast::<InputEventMouseMotion>() {
            self.mouse_mention += event.get_relative();
        }
    }
    fn process(&mut self, _delta: f32) {
        self.mouse_mention.y = self.mouse_mention.y.clamp(-1560., 1560.);
        let new_y = self.mouse_mention.x * -0.001;

        let new_x = self.mouse_mention.y * -0.001;
        self.base_mut().set_basis(Basis::from_euler(
            EulerOrder::YXZ,
            Vector3 {
                x: 0.,
                y: new_y,
                z: 0.,
            },
        ));
        let mut head = self.base_mut().get_node_as::<Node3D>("Head");

        head.set_basis(Basis::from_euler(
            EulerOrder::YXZ,
            Vector3 {
                x: new_x,
                y: 0.,
                z: 0.,
            },
        ));

        let mut block_texture = self.base_mut().get_node_as::<TextureRect>("TextureRect");

        let input = Input::singleton();

        if input.is_action_just_pressed("prev_block") {
            self.selected_block -= 1;
        } else if input.is_action_just_pressed("next_block") {
            self.selected_block += 1;
        }
        self.selected_block = wrapi(self.selected_block, 1, 30);

        let uv = calculate_block_uvs(self.selected_block);

        let Some(mut texture) = block_texture.get_texture() else {
            return;
        };
        texture.set(
            "region",
            &Rect2::new(uv[0] * 512., Vector2::ONE * 64.).to_variant(),
        );
        block_texture.set_texture(&texture);

        //let mut raycast: Gd<RayCast3D> = self.base_mut().get_node_as("Head/RayCast3d");

        //let position = raycast.get_collision_point();
        //let ray_normal = raycast.get_collision_normal();
    }
    fn physics_process(&mut self, delta: f32) {
        let input = Input::singleton();
        let movement_vec2 =
            input.get_vector("move_left", "move_right", "move_forward", "move_back");

        let mut movement =
            self.base().get_transform().basis * Vector3::new(movement_vec2.x, 0., movement_vec2.y);

        let friction = self.movement_friction();
        let speed = self.movement_speed();
        movement *= speed;

        let mut velocity = self.base().get_velocity();
        velocity.y -= self.gravity * delta;

        velocity.x *= friction;
        velocity.z *= friction;

        velocity += Vector3::new(movement.x, 0., movement.z);
        self.base_mut().set_velocity(velocity);
        self.base_mut().move_and_slide();

        if self.base().is_on_floor() && input.is_action_pressed("jump") {
            velocity.y = 7.5;
            self.base_mut().set_velocity(velocity);
        }
    }
}

impl Player {
    fn movement_friction(&self) -> f32 {
        if self.base().is_on_floor() {
            MOVEMENT_FRICTION_GROUND
        } else {
            MOVEMENT_FRICTION_ARE
        }
    }
    fn movement_speed(&self) -> f32 {
        if self.base().is_on_floor() {
            MOVEMENT_SPEED_GROUND
        } else {
            MOVEMENT_SPEED_ARE
        }
    }
}
