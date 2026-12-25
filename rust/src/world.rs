use godot::classes::CharacterBody3D;
use godot::classes::INode3D;
use godot::classes::Node;
use godot::classes::Node3D;

use godot::global::clampf;
use godot::prelude::*;

use crate::chunk::Chunk;
use crate::settings::*;
use std::collections::HashMap;

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct MainWorld {
    base: Base<Node3D>,
    old_player_chunk: Vector3i,
    deleting: bool,
    generating: bool,
    effective_render_distance: i32,
    chunks: HashMap<Vector3i, Gd<Chunk>>,
}

impl MainWorld {
    fn player(&self) -> Gd<CharacterBody3D> {
        self.base().get_node_as("Player")
    }

    fn delete_far_away_chunks(&mut self, player_chunk: Vector3i) {
        self.old_player_chunk = player_chunk;
        self.effective_render_distance = 1.max(self.effective_render_distance - 1);

        let mut deleted_this_frame = 0;

        let max_deletions = (2 * (RENDER_DISTANCE_I - self.effective_render_distance)).clamp(2, 8);

        for (chunk_position_key, mut chunk) in self.chunks.clone().into_iter() {
            if player_chunk.distance_to(chunk_position_key) <= DELETE_DISTANCE {
                continue;
            }

            let chunk_bind = chunk.bind();
            let mut task = chunk_bind.task.lock().unwrap();
            if let Some(task) = task.take() {
                task.cancel();
            }

            drop(task);
            drop(chunk_bind);
            chunk.queue_free();

            godot_print!("deleted {}", chunk_position_key);
            self.chunks.remove(&chunk_position_key);
            deleted_this_frame += 1;

            if deleted_this_frame > max_deletions {
                self.deleting = true;
                return;
            }
        }
        self.deleting = false;
    }
}

#[godot_api]
impl MainWorld {
    #[func]
    pub fn get_block_global_position(&self, block_global_position: Vector3i) -> i32 {
        let chunk_position = block_global_position / CHUNK_SIZE_I;

        if let Some(chunk) = self.chunks.get(&chunk_position) {
            let chunk_bind = chunk.bind();
            let sub_position = block_global_position
                .to_vector3()
                .posmod(CHUNK_SIZE)
                .to_vector3i();
            let data = &chunk_bind.data;
            if let Some(position) = data.get(&sub_position) {
                return *position;
            }
        }

        0
    }
}

#[godot_api]
impl INode3D for MainWorld {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            base,
            old_player_chunk: Vector3i::ZERO,
            deleting: false,
            generating: true,
            effective_render_distance: 0,
            chunks: HashMap::new(),
        }
    }
    fn process(&mut self, _delta: f64) {
        let player = self.player();

        let mut player_chunk: Vector3i = (player.get_transform().origin / CHUNK_SIZE)
            .round()
            .to_vector3i();

        if self.deleting || self.old_player_chunk != player_chunk {
            self.delete_far_away_chunks(player_chunk);
            self.generating = true;
        }
        if !self.generating {
            return;
        }
        let velocity = player.get_velocity();
        player_chunk.y += clampf(
            velocity.y as f64,
            -RENDER_DISTANCE as f64 / 4.,
            RENDER_DISTANCE as f64 / 4.,
        )
        .round() as i32;

        for x in player_chunk.x - self.effective_render_distance
            ..player_chunk.x + self.effective_render_distance
        {
            for y in player_chunk.y - self.effective_render_distance
                ..player_chunk.y + self.effective_render_distance
            {
                for z in player_chunk.z - self.effective_render_distance
                    ..player_chunk.z + self.effective_render_distance
                {
                    let chunk_position = Vector3i::new(x, y, z);
                    if player_chunk
                        .to_vector3()
                        .distance_to(chunk_position.to_vector3())
                        > RENDER_DISTANCE
                    {
                        continue;
                    }
                    if self.chunks.contains_key(&chunk_position) {
                        continue;
                    }
                    let mut chunk = Chunk::new_alloc();
                    chunk.bind_mut().chunk_position = chunk_position;
                    self.base_mut()
                        .get_node_as::<Node>("TheWorld")
                        .add_child(&chunk);
                    self.chunks.insert(chunk_position, chunk);
                    return;
                }
            }
        }

        if self.effective_render_distance < RENDER_DISTANCE as i32 {
            self.effective_render_distance += 1;
        } else {
            self.generating = false
        }
    }
}
