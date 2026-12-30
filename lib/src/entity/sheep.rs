use rand::{Rng, rng};

use super::*;

#[derive(Debug, PartialEq, Clone)]
pub struct Sheep {
	pub common: CommonEntity,
	pub mob: CommonMob,
	pub breedable_mob: BreedableMob,
	pub color: u8,
	pub sheared: bool,
}

const FOOD: &[&str] = &["minecraft:wheat"];

impl CommonEntityTrait for Sheep {
	fn new(data: CommonEntity, extra_nbt: NbtListTag) -> Self {
		let mob = CommonMob::from_nbt(extra_nbt.clone());
		let breedable_mob = BreedableMob::from_nbt(extra_nbt.clone());

		return Self {
			common: data,
			mob,
			breedable_mob,
			color: extra_nbt.get_child("Color").unwrap_or(&NbtTag::Byte(String::new(), 0)).as_byte(),
			sheared: extra_nbt.get_child("Sheared").unwrap_or(&NbtTag::Byte(String::new(), 0)).as_byte() == 1,
		};
	}

	fn interact(
		&mut self,
		held_item: &Slot,
		dimension: &mut Dimension,
		players_clone: &[Player],
		_players: &mut [Player],
		player_uuid: u128,
		packet_sender: &PacketSender,
		entity_id_manager: &EntityIdManager,
		_block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) -> Vec<EntityTickOutcome> {
		if !held_item.is_empty() && held_item.get_item_name() == "minecraft:shears" && !self.sheared {
			self.sheared = true;

			let mut rng = rng();
			let wool_drops = rng.random_range(1..=3);
			let wool_slot =
				Slot::new_from_name("minecraft:white_wool", wool_drops).expect("seems like minecraft:white_wool isnt an item anymore");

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
				item: wool_slot,
				owner: player_uuid,
				pickup_delay: 0,
				thrower: player_uuid,
			};

			self.resend_metadata_to_players(players_clone, packet_sender, &dimension.name);

			return vec![EntityTickOutcome::AddEntity(Box::new(Entity::Item(item_entity)))];
		} else {
			return Vec::new();
		}
	}

	fn to_nbt_extras(&self) -> Vec<NbtTag> {
		return vec![
			self.mob.to_nbt(),
			self.breedable_mob.to_nbt(),
			vec![NbtTag::Byte("Color".to_string(), self.color), NbtTag::Byte("Sheared".to_string(), if self.sheared { 1 } else { 0 })],
		]
		.into_iter()
		.flatten()
		.collect();
	}

	fn feed(&mut self, held_item: &Slot, packet_sender: &PacketSender, players_clone: &[Player], dimension_name: &str) -> bool {
		return self.feed_breedable_mob(held_item, packet_sender, players_clone, dimension_name);
	}

	fn extra_tick(
		&mut self,
		dimension: &Dimension,
		players: &[Player],
		packet_sender: &PacketSender,
		entity_id_manager: &EntityIdManager,
		block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) -> Vec<EntityTickOutcome> {
		let mut output: Vec<EntityTickOutcome> = Vec::new();
		if self.sheared {
			let mut rng = rng();

			if rng.random_ratio(1, 1000) {
				let position =
					BlockPosition { y: self.get_common_entity_data().position.y as i16 - 1, ..self.get_common_entity_data().position.into() };
				let block = dimension.get_block(position).unwrap_or(0);
				let grass_block = data::blocks::get_block_from_name("minecraft:grass_block", block_state_data);
				if block == grass_block.states[grass_block.default_state].id {
					let dirt_block = data::blocks::get_block_from_name("minecraft:dirt", block_state_data);
					output.push(EntityTickOutcome::ReplaceBlock(position, dirt_block.states[dirt_block.default_state].id));

					self.sheared = false;

					self.resend_metadata_to_players(players, packet_sender, &dimension.name);
				}
			}
		}

		output.append(&mut self.tick_breedable_mob(dimension, players, packet_sender, entity_id_manager, block_state_data));
		return output;
	}

	fn get_type(&self) -> i32 {
		return data::entities::get_id_from_name("minecraft:sheep");
	}

	fn get_metadata(&self) -> Vec<EntityMetadata> {
		let mut output: Vec<EntityMetadata> = Vec::new();

		if self.breedable_mob.age < 0 {
			output.push(EntityMetadata { index: 16, value: EntityMetadataValue::Boolean(true) })
		} else {
			output.push(EntityMetadata { index: 16, value: EntityMetadataValue::Boolean(false) })
		}

		let mut value: u8 = 0;
		value += self.color & 0x0F;
		if self.sheared {
			value += 0x10;
		}
		output.push(EntityMetadata { index: 17, value: EntityMetadataValue::Byte(value) });

		return output;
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

	fn is_mob(&self) -> bool {
		return true;
	}

	fn get_mob_data(&self) -> &CommonMob {
		return &self.mob;
	}

	fn get_mob_data_mut(&mut self) -> &mut CommonMob {
		return &mut self.mob;
	}

	fn set_mob_data(&mut self, common_mob_data: CommonMob) {
		self.mob = common_mob_data;
	}

	//(height, width) https://minecraft.wiki/w/Hitbox
	fn get_hitbox(&self) -> (f64, f64) {
		return (1.3, 0.9);
	}

	fn get_eye_height(&self) -> f64 {
		return 1.235;
	}

	fn get_mob_type(&self) -> MobType {
		return MobType::Creature;
	}
}

impl BreedableMobTrait for Sheep {
	fn get_breedable_data(&self) -> &BreedableMob {
		return &self.breedable_mob;
	}

	fn get_breedable_data_mut(&mut self) -> &mut BreedableMob {
		return &mut self.breedable_mob;
	}

	fn get_food(&self) -> &[&'static str] {
		return FOOD;
	}
}
