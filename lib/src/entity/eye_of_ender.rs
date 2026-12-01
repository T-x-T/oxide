use super::*;

pub const LIFETIME_TICKS: u8 = 60;

#[derive(Debug, PartialEq, Clone)]
pub struct EyeOfEnder {
	pub common: CommonEntity,
	pub destroy_in_ticks: u8,
}

impl CommonEntityTrait for EyeOfEnder {
	fn new(data: CommonEntity, _extra_nbt: NbtListTag) -> Self {
		return Self { common: data, destroy_in_ticks: LIFETIME_TICKS };
	}

	fn to_nbt_extras(&self) -> Vec<NbtTag> {
		return vec![];
	}

	fn get_type(&self) -> i32 {
		return data::entities::get_id_from_name("minecraft:eye_of_ender");
	}

	fn get_metadata(&self) -> Vec<EntityMetadata> {
		return Vec::new();
	}

	fn get_common_entity_data(&self) -> &CommonEntity {
		return &self.common;
	}

	fn get_common_entity_data_mut(&mut self) -> &mut CommonEntity {
		return &mut self.common;
	}

	fn set_common_entity_data(&mut self, common_entity_data: CommonEntity) {
		self.common = common_entity_data;
	}

	//(height, width) https://minecraft.wiki/w/Hitbox
	fn get_hitbox(&self) -> (f64, f64) {
		return (0.25, 0.25);
	}

	fn extra_tick(
		&mut self,
		_dimension: &Dimension,
		_players: &[Player],
		_packet_sender: &PacketSender,
		entity_id_manager: &EntityIdManager,
		_block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) -> Vec<EntityTickOutcome> {
		if self.destroy_in_ticks > 0 {
			self.destroy_in_ticks -= 1;
			return Vec::new();
		} else {
			let item_entity = ItemEntity {
				common: CommonEntity {
					position: self.common.position,
					velocity: EntityPosition { x: 0.0, y: 1.0, z: 0.0, yaw: 0.0, pitch: 0.0 },
					uuid: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros(), //TODO: add proper UUID
					entity_id: entity_id_manager.get_new(),
					collision_shape: CollisionShape::new_from_cuboid(
						Cuboid { x1: -0.5, y1: 0.0, z1: -0.5, x2: 0.5, y2: 0.5, z2: 0.5 },
						self.common.position,
					),
					..Default::default()
				},
				age: 0,
				health: 5,
				item: Slot::new_from_name("minecraft:ender_eye", 1).expect("minecraft:ender_eye isnt an item anymore????"),
				owner: 0,
				pickup_delay: 0,
				thrower: 0,
			};
			return vec![EntityTickOutcome::RemoveSelf, EntityTickOutcome::AddEntity(Box::new(Entity::Item(item_entity)))];
		}
	}
}
