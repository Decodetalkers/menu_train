use godot::builtin::VarDictionary;
use godot::classes::BoxShape3D;
use godot::classes::CollisionShape3D;
use godot::classes::IStaticBody3D;
use godot::classes::Material;
use godot::classes::MeshInstance3D;
use godot::classes::StaticBody3D;
use godot::classes::SurfaceTool;
use godot::classes::mesh;
use godot::prelude::*;
use std::cell::OnceCell;

use crate::settings::*;
use crate::world::MainWorld;

fn flat(chunk_position: Vector3i) -> VarDictionary {
    if chunk_position.y != -1 {
        return VarDictionary::new();
    }
    let mut data = VarDictionary::new();

    for x in 0..CHUNK_SIZE_I {
        for z in 0..CHUNK_SIZE_I {
            data.set(Vector3i { x, y: 0, z }, 3);
        }
    }

    data
}

#[derive(GodotClass)]
#[class(base=StaticBody3D)]
pub struct Chunk {
    pub chunk_position: Vector3i,
    base: Base<StaticBody3D>,
    pub data: VarDictionary,
    world: OnceCell<Gd<MainWorld>>,
}

#[inline]
fn calculate_block_verts(Vector3i { x, y, z }: Vector3i) -> Vec<Vector3> {
    let x = x as f32;
    let y = y as f32;
    let z = z as f32;
    vec![
        Vector3::new(x, y, z),
        Vector3::new(x, y, z + 1.),
        Vector3::new(x, y + 1., z),
        Vector3::new(x, y + 1., z + 1.),
        Vector3::new(x + 1., y, z),
        Vector3::new(x + 1., y, z + 1.),
        Vector3::new(x + 1., y + 1., z),
        Vector3::new(x + 1., y + 1., z + 1.),
    ]
}

fn calculate_block_uvs(block_id: i32) -> Vec<Vector2> {
    let row = (block_id / TEXTURE_SHEET_WIDTH) as f32;
    let col = (block_id % TEXTURE_SHEET_WIDTH) as f32;
    vec![
        TEXTURE_TILE_SIZE * Vector2::new(col + 0.01, row + 0.01),
        TEXTURE_TILE_SIZE * Vector2::new(col + 0.01, row + 0.99),
        TEXTURE_TILE_SIZE * Vector2::new(col + 0.99, row + 0.01),
        TEXTURE_TILE_SIZE * Vector2::new(col + 0.99, row + 0.99),
    ]
}

impl Chunk {
    fn world(&self) -> &Gd<MainWorld> {
        self.world.get().unwrap()
    }
    #[allow(unused)]
    fn world_mut(&mut self) -> &mut Gd<MainWorld> {
        self.world.get_mut().unwrap()
    }
}

#[inline]
fn is_block_transparent(block_id: i32) -> bool {
    block_id == 0 || (block_id > 25 && block_id < 30)
}

fn draw_block_face(surface_tool: &mut SurfaceTool, verts: [Vector3; 4], uvs: &[Vector2]) {
    surface_tool.set_uv(uvs[1]);
    surface_tool.add_vertex(verts[1]);
    surface_tool.set_uv(uvs[2]);
    surface_tool.add_vertex(verts[2]);
    surface_tool.set_uv(uvs[3]);
    surface_tool.add_vertex(verts[3]);

    surface_tool.set_uv(uvs[2]);
    surface_tool.add_vertex(verts[2]);
    surface_tool.set_uv(uvs[1]);
    surface_tool.add_vertex(verts[1]);
    surface_tool.set_uv(uvs[0]);
    surface_tool.add_vertex(verts[0]);
}

#[godot_api]
impl Chunk {
    pub fn generate_chunk_mesh(mut this: Gd<Self>) {
        let mut this = this.bind_mut();
        if this.data.is_empty() {
            return;
        }
        let mut surface_tool = SurfaceTool::new_gd();
        surface_tool.begin(mesh::PrimitiveType::TRIANGLES);

        for block_position in this.data.keys_shared() {
            let block_id = this.data.get(&block_position).unwrap();
            this.draw_block_mesh(
                &mut surface_tool,
                block_position.clone().try_to().unwrap(),
                block_id.try_to().unwrap(),
            );
        }

        surface_tool.generate_normals();
        surface_tool.generate_tangents();
        surface_tool.index();

        let array_mesh = surface_tool.commit().unwrap();
        let mut mi = MeshInstance3D::new_alloc();
        mi.set_mesh(&array_mesh);

        mi.set_material_override(&load::<Material>("res://meterials/material.tres"));

        this.base_mut()
            .callable("add_child")
            .call_deferred(&[mi.to_variant()]);
    }

    fn generate_chunk_collider(&mut self) {
        if self.data.is_empty() {
            self.create_block_collider(Vector3i::ZERO);
            self.base_mut().set_collision_layer(0);
            self.base_mut().set_collision_mask(0);
            return;
        }
        self.base_mut().set_collision_layer(0xFFFFF);
        self.base_mut().set_collision_mask(0xFFFFF);
        let mut positions = vec![];
        for block_position in self.data.keys_shared() {
            let block_id = self.data.get(&block_position).unwrap();
            let block_id: i32 = block_id.try_to().unwrap();
            if block_id != 27 && block_id != 28 {
                positions.push(block_position.try_to().unwrap());
            }
        }
        for position in positions {
            self.create_block_collider(position);
        }
    }

    fn create_block_collider(&mut self, block_sub_position: Vector3i) {
        let mut collider = CollisionShape3D::new_alloc();
        let shape = BoxShape3D::new_gd();
        collider.set_shape(&shape);
        collider.get_transform().origin = block_sub_position.to_vector3() + Vector3::ONE / 2.;
        self.base_mut().add_child(&collider);
    }

    fn draw_block_mesh(
        &self,
        surface_tool: &mut SurfaceTool,
        block_sub_position: Vector3i,
        block_id: i32,
    ) {
        let verts = calculate_block_verts(block_sub_position);
        let uvs = calculate_block_uvs(block_id);
        let mut top_uvs = uvs.clone();
        let mut bottom_uvs = uvs.clone();

        if block_id == 27 || block_id == 28 {
            draw_block_face(surface_tool, [verts[2], verts[0], verts[7], verts[5]], &uvs);
            draw_block_face(surface_tool, [verts[7], verts[5], verts[2], verts[5]], &uvs);
            draw_block_face(surface_tool, [verts[3], verts[1], verts[6], verts[4]], &uvs);
            draw_block_face(surface_tool, [verts[6], verts[4], verts[3], verts[1]], &uvs);
            return;
        }

        if block_id == 3 {
            top_uvs = calculate_block_uvs(0);
            bottom_uvs = calculate_block_uvs(2);
        } else if block_id == 5 {
            top_uvs = calculate_block_uvs(31);
            bottom_uvs = top_uvs.clone();
        } else if block_id == 12 {
            top_uvs = calculate_block_uvs(30);
            bottom_uvs = top_uvs.clone();
        } else if block_id == 19 {
            top_uvs = calculate_block_uvs(4);
            bottom_uvs = top_uvs.clone();
        }
        let world = self.world().bind();

        let mut other_block_position = block_sub_position + Vector3i::LEFT;
        let mut other_block_id = 0;
        if other_block_position.x == -1 {
            other_block_id = world.get_block_global_position(other_block_position);
        } else if self.data.contains_key(other_block_position) {
            other_block_id = self
                .data
                .get(other_block_position)
                .unwrap()
                .try_to()
                .unwrap();
        }

        if block_id != other_block_id && is_block_transparent(other_block_id) {
            draw_block_face(surface_tool, [verts[2], verts[0], verts[3], verts[1]], &uvs);
        }

        other_block_position = block_sub_position * Vector3i::RIGHT;
        other_block_id = 0;
        if other_block_position.x == CHUNK_SIZE_I {
            other_block_id = world.get_block_global_position(other_block_position);
        } else if self.data.contains_key(other_block_position) {
            other_block_id = self
                .data
                .get(other_block_position)
                .unwrap()
                .try_to()
                .unwrap();
        }

        if block_id != other_block_id && is_block_transparent(other_block_id) {
            draw_block_face(surface_tool, [verts[7], verts[5], verts[6], verts[4]], &uvs);
        }

        other_block_position = block_sub_position + Vector3i::FORWARD;
        other_block_id = 0;
        if other_block_position.z == -1 {
            other_block_id = world.get_block_global_position(other_block_position);
        } else if self.data.contains_key(other_block_position) {
            other_block_id = self
                .data
                .get(other_block_position)
                .unwrap()
                .try_to()
                .unwrap();
        }

        if block_id != other_block_id && is_block_transparent(other_block_id) {
            draw_block_face(surface_tool, [verts[6], verts[4], verts[2], verts[0]], &uvs);
        }

        other_block_position = block_sub_position + Vector3i::BACK;
        other_block_id = 0;
        if other_block_position.z == CHUNK_SIZE_I {
            other_block_id = world.get_block_global_position(other_block_position);
        } else if self.data.contains_key(other_block_position) {
            other_block_id = self
                .data
                .get(other_block_position)
                .unwrap()
                .try_to()
                .unwrap();
        }

        if block_id != other_block_id && is_block_transparent(other_block_id) {
            draw_block_face(surface_tool, [verts[3], verts[1], verts[7], verts[5]], &uvs);
        }

        other_block_position = block_sub_position + Vector3i::DOWN;
        other_block_id = 0;
        if other_block_position.y == -1 {
            other_block_id = world.get_block_global_position(other_block_position);
        } else if self.data.contains_key(other_block_position) {
            other_block_id = self
                .data
                .get(other_block_position)
                .unwrap()
                .try_to()
                .unwrap();
        }

        if block_id != other_block_id && is_block_transparent(other_block_id) {
            draw_block_face(
                surface_tool,
                [verts[4], verts[5], verts[0], verts[1]],
                &bottom_uvs,
            );
        }

        other_block_position = block_sub_position + Vector3i::UP;
        other_block_id = 0;
        if other_block_position.y == CHUNK_SIZE_I {
            other_block_id = world.get_block_global_position(other_block_position);
        } else if self.data.contains_key(other_block_position) {
            other_block_id = self
                .data
                .get(other_block_position)
                .unwrap()
                .try_to()
                .unwrap();
        }

        if block_id != other_block_id && is_block_transparent(other_block_id) {
            draw_block_face(
                surface_tool,
                [verts[2], verts[3], verts[6], verts[7]],
                &top_uvs,
            );
        }
    }
}

#[godot_api]
impl IStaticBody3D for Chunk {
    fn init(base: Base<StaticBody3D>) -> Self {
        Self {
            base,
            chunk_position: Vector3i::ZERO,
            data: VarDictionary::new(),
            world: OnceCell::new(),
        }
    }
    fn ready(&mut self) {
        let world: Gd<MainWorld> = self
            .base()
            .get_parent()
            .unwrap()
            .get_parent()
            .unwrap()
            .cast();
        self.world.set(world).unwrap();
        let mut transform = self.base().get_transform();
        transform.origin = (self.chunk_position * (CHUNK_SIZE as i32)).to_vector3();
        self.base_mut().set_transform(transform);
        self.data = flat(self.chunk_position);

        let name = self.chunk_position.to_string();
        self.base_mut().set_name(&name);

        self.generate_chunk_collider();
        let this = self.to_gd();

        let _guard = self.base_mut();

        godot::task::spawn(async move {
            Self::generate_chunk_mesh(this);
        });
    }
}
