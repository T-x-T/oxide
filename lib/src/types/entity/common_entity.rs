use crate::block;

use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommonEntity {
	pub position: EntityPosition,
	pub last_position: EntityPosition,
	pub velocity: EntityPosition,
	pub uuid: u128,
	pub entity_id: i32,
	pub air: i16,
	pub custom_name: NbtTag,
	pub custom_name_visible: bool,
	pub data: NbtTag,
	pub fall_distance: f64,
	pub ticks_until_fire_is_out: i16,
	pub is_glowing: bool,
	pub has_visual_fire: bool,
	pub invulnerable: bool,
	pub no_gravity: bool,
	pub on_ground: bool,
	pub passengers: Vec<Entity>,
	pub portal_cooldown: i32,
	pub is_silent: bool,
	pub scoreboard_tags: Vec<NbtListTag>,
	pub ticks_frozen: i32,
	pub debug_data_pathfinding: Option<DebugEntityPath>,
	pub collision_shape: CollisionShape,
	pub current_path: Vec<BlockPosition>,
	pub current_path_ttl: u8,
}

#[derive(Debug)]
pub enum AiBehavior {
	Idle,
	MoveTowardsPlayer,
	MoveTowardsPlayerWithMinDistance(f64),
	Wander,
	EnderDragon,
}

#[derive(Debug)]
pub enum AiExecutionResult {
	DoNothing,
	ApplyVelocity(EntityPosition),
}

pub trait CommonEntityTrait {
	fn new(data: CommonEntity, extra_nbt: NbtListTag) -> Self
	where
		Self: Sized;
	fn from_nbt(value: NbtListTag, entity_id_manager: &EntityIdManager) -> Self
	where
		Self: std::marker::Sized,
	{
		let mut common_data = CommonEntity { entity_id: entity_id_manager.get_new(), ..Default::default() };

		let x = value.get_child("Pos").unwrap().as_list()[0].as_double();
		let y = value.get_child("Pos").unwrap().as_list()[1].as_double();
		let z = value.get_child("Pos").unwrap().as_list()[2].as_double();
		let yaw = value.get_child("Rotation").unwrap().as_list()[0].as_float();
		let pitch = value.get_child("Rotation").unwrap().as_list()[1].as_float();

		common_data.position = EntityPosition { x, y, z, yaw, pitch };

		if value.get_child("Motion").is_some() {
			common_data.velocity = EntityPosition {
				x: value.get_child("Motion").unwrap().as_list()[0].as_double(),
				y: value.get_child("Motion").unwrap().as_list()[1].as_double(),
				z: value.get_child("Motion").unwrap().as_list()[2].as_double(),
				yaw,
				pitch,
			};
		}

		common_data.uuid = value
			.get_child("UUID")
			.unwrap()
			.as_int_array()
			.into_iter()
			.enumerate()
			.map(|x| (x.1 as u128) << (32 * (3 - x.0)))
			.reduce(|a, b| a | b)
			.unwrap();

		if let Some(value) = value.get_child("Air") {
			common_data.air = value.as_short();
		}

		if let Some(value) = value.get_child("CustomName") {
			common_data.custom_name = value.clone();
		}

		if let Some(value) = value.get_child("CustomNameVisible") {
			common_data.custom_name_visible = value.as_byte() == 1;
		}

		if let Some(value) = value.get_child("data") {
			common_data.data = value.clone();
		}

		if let Some(value) = value.get_child("fall_distance") {
			common_data.fall_distance = value.as_double();
		}

		if let Some(value) = value.get_child("Fire") {
			common_data.ticks_until_fire_is_out = value.as_short();
		}

		if let Some(value) = value.get_child("Glowing") {
			common_data.is_glowing = value.as_byte() == 1;
		}

		if let Some(value) = value.get_child("HasVisualFire") {
			common_data.has_visual_fire = value.as_byte() == 1;
		}

		if let Some(value) = value.get_child("Invulnerable") {
			common_data.invulnerable = value.as_byte() == 1;
		}

		if let Some(value) = value.get_child("NoGravity") {
			common_data.no_gravity = value.as_byte() == 1;
		}

		if let Some(value) = value.get_child("OnGround") {
			common_data.on_ground = value.as_byte() == 1;
		}

		if let Some(_value) = value.get_child("Passengers") {
			//TODO: actually implement this
			common_data.passengers = Vec::new();
		}

		if let Some(value) = value.get_child("PortalCooldown") {
			common_data.portal_cooldown = value.as_int();
		}

		if let Some(value) = value.get_child("Silent") {
			common_data.is_silent = value.as_byte() == 1;
		}

		if let Some(value) = value.get_child("Tags") {
			common_data.scoreboard_tags = value.as_list().clone();
		}

		if let Some(value) = value.get_child("TicksFrozen") {
			common_data.ticks_frozen = value.as_int();
		}

		let mut new_entity = Self::new(common_data, value.clone());

		let (height, width) = new_entity.get_hitbox();
		let cuboid = Cuboid { x1: -(width / 2.0), y1: 0.0, z1: -(width / 2.0), x2: width / 2.0, y2: height, z2: width / 2.0 };

		new_entity.get_common_entity_data_mut().collision_shape =
			CollisionShape::new_from_cuboid(cuboid, new_entity.get_common_entity_data().position);

		return new_entity;
	}

	fn get_common_entity_data(&self) -> &CommonEntity;
	fn get_common_entity_data_mut(&mut self) -> &mut CommonEntity;
	fn get_common_entity_data_cloned(&self) -> CommonEntity {
		return self.get_common_entity_data().clone();
	}
	fn set_common_entity_data(&mut self, common_entity_data: CommonEntity);
	fn get_type(&self) -> i32;
	fn get_type_string(&self) -> &'static str {
		return data::entities::get_name_from_id(self.get_type());
	}
	fn get_mob_type(&self) -> MobType {
		panic!("{} is not a mob", data::entities::get_name_from_id(self.get_type()));
	}
	fn get_metadata(&self) -> Vec<crate::packets::clientbound::play::EntityMetadata>;

	fn is_mob(&self) -> bool {
		return false;
	}
	fn get_mob_data(&self) -> &CommonMob {
		panic!("{} is not a mob", data::entities::get_name_from_id(self.get_type()));
	}
	fn get_mob_data_mut(&mut self) -> &mut CommonMob {
		panic!("{} is not a mob", data::entities::get_name_from_id(self.get_type()));
	}
	fn set_mob_data(&mut self, _common_mob_data: CommonMob) {
		panic!("{} is not a mob", data::entities::get_name_from_id(self.get_type()));
	}

	fn tick(
		&mut self,
		dimension: &Dimension,
		players: &[Player],
		packet_sender: &PacketSender,
		entity_id_manager: &EntityIdManager,
		block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) -> Vec<EntityTickOutcome> {
		let mut output: Vec<EntityTickOutcome> = Vec::new();

		//Mob death
		if self.is_mob() {
			let mob_data = self.get_mob_data_mut();

			if mob_data.death_time == 20 {
				return vec![EntityTickOutcome::RemoveSelf];
			}

			if mob_data.death_time > 0 {
				mob_data.death_time += 1;
				return Vec::new();
			}

			mob_data.alive_for_ticks += 1;

			if mob_data.hurt_time > 0 {
				mob_data.hurt_time -= 1;
			}

			if mob_data.health <= 0.0 {
				mob_data.death_time = 1;
				if self.get_type_string() == "minecraft:ender_dragon" {
					packet_sender.send_packet_to_everyone(
						players,
						crate::packets::clientbound::play::BossBar::PACKET_ID,
						crate::packets::clientbound::play::BossBar { uuid: 0, action: crate::packets::clientbound::play::BossBarAction::Remove },
					);
					output.push(EntityTickOutcome::EnderDragonKilled);
				}
				output.push(EntityTickOutcome::SelfDied);
				return output;
			}
		}

		//Remove hostile spawnable mobs that are too far away from players
		let all_hostile_spawnable_mobs: Vec<&str> = vec![
			crate::HOSTILE_END_SPAWNABLE_MOBS.to_vec(),
			crate::HOSTILE_NETHER_SPAWNABLE_MOBS.to_vec(),
			crate::HOSTILE_OVERWORLD_SPAWNABLE_MOBS.to_vec(),
		]
		.into_iter()
		.flatten()
		.collect();
		if all_hostile_spawnable_mobs.contains(&self.get_type_string()) {
			let distance_to_closest_player = players
				.iter()
				.filter(|x| x.get_dimension() == dimension.name) //this means we dont despawn if there are no players in current dimension
				.map(|x| x.get_position().distance_to(self.get_common_entity_data().position))
				.min_by(|a, b| a.total_cmp(b))
				.unwrap_or_default();

			if distance_to_closest_player > 128.0 {
				return vec![EntityTickOutcome::RemoveSelf];
			}
		}

		//movement stuffs (skip for players)
		if self.get_type_string() != "minecraft:player" {
			//gravity
			if self.get_type_string() != "minecraft:eye_of_ender" && self.get_type_string() != "minecraft:ender_dragon" {
				self.get_common_entity_data_mut().velocity.y -= 0.08;
			}

			//drag on velocity
			//the order in which these are applied differs between different entities, see https://minecraft.wiki/w/Entity#Motion
			let velocity = self.get_common_entity_data().velocity;
			self.get_common_entity_data_mut().velocity =
				EntityPosition { x: velocity.x * 0.91, y: velocity.y * 0.98, z: velocity.z * 0.91, ..velocity };

			//ai
			let mut velocity_from_ai = EntityPosition::default();
			let (ai_result, mut ai_tick_outcome) = self.execute_ai(players, dimension, block_state_data);
			match ai_result {
				AiExecutionResult::DoNothing => (),
				AiExecutionResult::ApplyVelocity(x) => velocity_from_ai = x,
			};
			output.append(&mut ai_tick_outcome);

			//collision detection
			let mut velocity = self.get_common_entity_data().velocity;
			velocity += velocity_from_ai;

			let old_position = self.get_common_entity_data().position;
			let mut next_position = old_position + velocity;

			let (mut x_collision_amount, mut y_collision_amount, mut z_collision_amount) = (0.0, 0.0, 0.0);
			let mut collision_shape = self.get_common_entity_data().collision_shape.clone();
			collision_shape.set_base_coordinates(next_position);

			let occupied_blocks = self.get_occupied_block_positions_between_entity_positions(old_position, next_position);
			for occupied_block in occupied_blocks {
				let block_state_id = dimension.get_block(occupied_block).unwrap_or(0);
				if collision_shape.collides_with(&crate::block::get_collision_shape(block_state_id, occupied_block, block_state_data)) {
					let collision_vector = (EntityPosition::from(occupied_block) - old_position) * velocity;

					x_collision_amount = collision_vector.x.abs();
					y_collision_amount = collision_vector.y.abs();
					z_collision_amount = collision_vector.z.abs();

					break;
				}
			}

			//this probably falls apart when colliding with two blocks at once
			if x_collision_amount > y_collision_amount && x_collision_amount > z_collision_amount {
				next_position.x = old_position.x;
				self.get_common_entity_data_mut().velocity.x = 0.0;
			}

			if y_collision_amount > x_collision_amount && y_collision_amount > z_collision_amount {
				next_position.y = old_position.y;
				self.get_common_entity_data_mut().velocity.y = 0.0;
			}

			if z_collision_amount > x_collision_amount && z_collision_amount > y_collision_amount {
				next_position.z = old_position.z;
				self.get_common_entity_data_mut().velocity.z = 0.0;
			}

			self.get_common_entity_data_mut().position = next_position;
			self.get_common_entity_data_mut().collision_shape.set_base_coordinates(next_position);

			if old_position != next_position {
				let packet = crate::packets::clientbound::play::UpdateEntityPosition {
					entity_id: self.get_common_entity_data().entity_id,
					delta_x: ((next_position.x * 4096.0) - (old_position.x * 4096.0)) as i16,
					delta_y: ((next_position.y * 4096.0) - (old_position.y * 4096.0)) as i16,
					delta_z: ((next_position.z * 4096.0) - (old_position.z * 4096.0)) as i16,
					on_ground: self.is_on_ground(dimension, block_state_data),
				};

				//TODO: this should be handled in the EntityTickOutcome handling, maybe with a new variant like EntityMoved
				packet_sender.send_packet_to_everyone_in_dimension(
					players,
					&dimension.name,
					crate::packets::clientbound::play::UpdateEntityPosition::PACKET_ID,
					packet,
				);

				output.push(EntityTickOutcome::Updated);
			}
		} //end movement stuff

		//fall damage
		if self.get_type_string() != "minecraft:item"
			&& self.get_type_string() != "minecraft:eye_of_ender"
			&& self.get_type_string() != "minecraft:ender_dragon"
		{
			let self_is_in_block_resetting_falldamage = self.is_in_fall_damage_resetting_block(dimension);
			if self_is_in_block_resetting_falldamage {
				self.get_common_entity_data_mut().fall_distance = 0.0;
			}
			if !self_is_in_block_resetting_falldamage {
				let distance_fallen_since_last_tick = self.get_common_entity_data().last_position.y - self.get_common_entity_data().position.y;
				if distance_fallen_since_last_tick > 0.0 {
					self.get_common_entity_data_mut().fall_distance += distance_fallen_since_last_tick;
				} else {
					let fall_damage_multiplier = 1.0; //will be important with enchantments and such
					let safe_fall_height = 4.0;
					let fall_damage = ((self.get_common_entity_data().fall_distance - safe_fall_height) * fall_damage_multiplier).ceil();
					if fall_damage > 0.0 {
						output.push(EntityTickOutcome::DamageSelf(fall_damage as f32));
					}
					self.get_common_entity_data_mut().fall_distance = 0.0;
				}
			}
		}

		//Portal teleportation
		if self.get_common_entity_data().last_position != self.get_common_entity_data().position {
			let position = EntityPosition {
				x: self.get_common_entity_data().position.x - 0.5,
				z: self.get_common_entity_data().position.z - 0.5,
				..self.get_common_entity_data().position
			};
			let blocks_to_check =
				[BlockPosition::from(position), BlockPosition { y: BlockPosition::from(position).y + 1, ..BlockPosition::from(position) }];

			let mut teleported = false;
			for block_to_check in blocks_to_check {
				let block_state_id = dimension.get_block(block_to_check).unwrap_or_default();
				if self.get_common_entity_data_mut().portal_cooldown == 0
					&& data::blocks::get_block_from_name("minecraft:nether_portal", block_state_data).states.iter().any(|x| x.id == block_state_id)
				{
					teleported = true;
					if dimension.name.as_str() == "minecraft:overworld" {
						output.push(EntityTickOutcome::UseNetherPortal("minecraft:the_nether".to_string()));
					} else {
						output.push(EntityTickOutcome::UseNetherPortal("minecraft:overworld".to_string()));
					}
				}
			}
			if teleported {
				self.get_common_entity_data_mut().portal_cooldown = 20;
			} else if self.get_common_entity_data().portal_cooldown > 0 {
				self.get_common_entity_data_mut().portal_cooldown -= 1;
			}

			let block_at_position = dimension.get_block(position.into()).unwrap_or_default();
			let end_portal_block_id = data::blocks::get_block_from_name("minecraft:end_portal", block_state_data).states.first().unwrap().id;
			if block_at_position == end_portal_block_id {
				if dimension.name.as_str() == "minecraft:the_end" {
					output.push(EntityTickOutcome::UseEndPortal("minecraft:overworld".to_string()));
				} else {
					output.push(EntityTickOutcome::UseEndPortal("minecraft:the_end".to_string()));
				}
			}
		}

		if self.get_common_entity_data().current_path_ttl > 0 {
			self.get_common_entity_data_mut().current_path_ttl -= 1;
		}

		output.append(&mut self.extra_tick(dimension, players, packet_sender, entity_id_manager, block_state_data));

		self.get_common_entity_data_mut().last_position = self.get_common_entity_data().position;

		return output;
	}

	fn extra_tick(
		&mut self,
		_dimension: &Dimension,
		_players: &[Player],
		_packet_sender: &PacketSender,
		_entity_id_manager: &EntityIdManager,
		_block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) -> Vec<EntityTickOutcome> {
		return Vec::new();
	}

	fn collides_with_blocks_at(
		&self,
		dimension: &Dimension,
		entity_position_to_check: EntityPosition,
		block_states: &HashMap<String, basic_types::blocks::Block>,
	) -> bool {
		let block_positions_to_check = self.get_occupied_block_positions_at_entity_position(entity_position_to_check);
		let mut entity_collision_shape = self.get_common_entity_data().collision_shape.clone();

		//seems like the center off the hitbox is offset by half a block from the entity position
		let x_offset = 0.5;
		let z_offset = 0.5;
		entity_collision_shape.set_base_coordinates(EntityPosition {
			x: entity_position_to_check.x + x_offset,
			z: entity_position_to_check.z + z_offset,
			..entity_position_to_check
		});

		for block_position_to_check in block_positions_to_check {
			let block_at_location = dimension.get_block(block_position_to_check).unwrap_or(0);
			let block_collision_shape = crate::block::get_collision_shape(block_at_location, block_position_to_check, block_states);

			if entity_collision_shape.collides_with(&block_collision_shape) {
				return true;
			}
		}

		return false;
	}

	fn is_on_ground(&self, dimension: &Dimension, block_states: &HashMap<String, basic_types::blocks::Block>) -> bool {
		return self.is_on_ground_at(dimension, self.get_common_entity_data().position, block_states);
	}

	fn is_on_ground_at(
		&self,
		dimension: &Dimension,
		mut position_to_check: EntityPosition,
		block_states: &HashMap<String, basic_types::blocks::Block>,
	) -> bool {
		position_to_check.y -= 0.1;
		return self.collides_with_blocks_at(dimension, position_to_check, block_states);
	}

	//(height, width) https://minecraft.wiki/w/Hitbox
	fn get_hitbox(&self) -> (f64, f64) {
		return (1.7, 0.6);
	}

	fn get_eye_height(&self) -> f64 {
		return 1.445;
	}

	fn get_occupied_block_positions(&self) -> Vec<BlockPosition> {
		return self.get_occupied_block_positions_at_entity_position(self.get_common_entity_data().position);
	}

	fn get_occupied_block_positions_at_entity_position(&self, position_to_check: EntityPosition) -> Vec<BlockPosition> {
		//seems like the center off the hitbox is offset by half a block from the entity position
		let x_offset = if position_to_check.x.abs() < 1.0 {
			0.0
		} else if position_to_check.x.is_sign_positive() {
			0.5
		} else {
			-0.5
		};
		let z_offset = if position_to_check.z.abs() < 1.0 {
			0.0
		} else if position_to_check.z.is_sign_positive() {
			0.5
		} else {
			-0.5
		};

		let (height, width) = self.get_hitbox();

		let x_min_float = position_to_check.x + x_offset - (width / 2.0);
		let x_max_float = position_to_check.x + x_offset + (width / 2.0);
		let x_min = if x_min_float.is_sign_positive() { x_min_float.floor() } else { x_min_float.ceil() } as i32;
		let x_max = if x_max_float.is_sign_positive() { x_max_float.floor() } else { x_max_float.ceil() } as i32;

		let y_min_float = position_to_check.y;
		let y_max_float = position_to_check.y + height - 0.01;
		let y_min = if y_min_float.is_sign_positive() { y_min_float.floor() } else { y_min_float.ceil() } as i16;
		let y_max = if y_max_float.is_sign_positive() { y_max_float.floor() } else { y_max_float.ceil() } as i16;

		let z_min_float = position_to_check.z + z_offset - (width / 2.0);
		let z_max_float = position_to_check.z + z_offset + (width / 2.0);
		let z_min = if z_min_float.is_sign_positive() { z_min_float.floor() } else { z_min_float.ceil() } as i32;
		let z_max = if z_max_float.is_sign_positive() { z_max_float.floor() } else { z_max_float.ceil() } as i32;

		let mut output: Vec<BlockPosition> = Vec::new();

		for x in x_min..=x_max {
			for y in y_min..=y_max {
				for z in z_min..=z_max {
					output.push(BlockPosition { x, y, z });
				}
			}
		}

		return output;
	}

	fn get_occupied_block_positions_between_entity_positions(
		&self,
		start_position: EntityPosition,
		end_position: EntityPosition,
	) -> Vec<BlockPosition> {
		let mut all_block_positions: Vec<BlockPosition> = start_position
			.calculate_line_positions_to(end_position)
			.into_iter()
			.flat_map(|x| self.get_occupied_block_positions_at_entity_position(x))
			.collect();

		all_block_positions.sort();
		all_block_positions.dedup();

		return all_block_positions;
	}

	fn get_default_ai_behavior(&self) -> AiBehavior {
		return AiBehavior::Idle;
	}

	fn execute_ai(
		&mut self,
		players: &[Player],
		dimension: &Dimension,
		block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) -> (AiExecutionResult, Vec<EntityTickOutcome>) {
		if self.is_mob() && self.get_mob_data().has_no_ai {
			return (AiExecutionResult::DoNothing, Vec::new());
		}
		let behavior = self.get_default_ai_behavior();

		return match behavior {
			AiBehavior::Idle => (AiExecutionResult::DoNothing, Vec::new()),
			AiBehavior::MoveTowardsPlayer => self.execute_ai_move_towards_player(players, dimension, block_state_data),
			AiBehavior::Wander => (self.execute_ai_wander(), Vec::new()),
			AiBehavior::MoveTowardsPlayerWithMinDistance(min_distance) => {
				let mut player_distances = players
					.iter()
					.map(|x| (x, self.get_common_entity_data().position.distance_to(x.get_position())))
					.filter(|x| x.1 < 25.0)
					.filter(|x| self.can_see_player(x.0, dimension, block_state_data))
					.collect::<Vec<(&Player, f64)>>();
				player_distances.sort_by(|a, b| a.1.total_cmp(&b.1));
				let closest_player = player_distances.first();

				if closest_player.is_some_and(|x| x.1 > min_distance) {
					self.execute_ai_move_towards_player(players, dimension, block_state_data)
				} else {
					(AiExecutionResult::DoNothing, Vec::new())
				}
			}
			AiBehavior::EnderDragon => (self.execute_ai_ender_dragon(), Vec::new()),
		};
	}

	fn execute_ai_wander(&mut self) -> AiExecutionResult {
		if self.get_mob_data().wander_to.is_none() || self.get_mob_data().wandered_for > 200 {
			let mut rng = rand::rng();
			let block_pos_of_entity = BlockPosition::from(self.get_common_entity_data().position);

			self.get_mob_data_mut().wander_to = Some(BlockPosition {
				x: block_pos_of_entity.x + rng.random_range(-10..10),
				y: block_pos_of_entity.y,
				z: block_pos_of_entity.z + rng.random_range(-10..10),
			});

			self.get_mob_data_mut().wandered_for = 0;
		}

		self.get_mob_data_mut().wandered_for += 1;

		let velocity_towards_goal = EntityPosition::from(self.get_mob_data().wander_to.unwrap()) - self.get_common_entity_data().position;
		let distance_towards_goal = self.get_common_entity_data().position.distance_to(self.get_mob_data().wander_to.unwrap().into());
		if distance_towards_goal < 1.0 {
			self.get_mob_data_mut().wander_to = None;
			return AiExecutionResult::DoNothing;
		} else {
			let speed = 0.02;
			return AiExecutionResult::ApplyVelocity(EntityPosition {
				x: (velocity_towards_goal.x / (distance_towards_goal + 1.0)) * speed,
				y: 0.0,
				z: (velocity_towards_goal.z / (distance_towards_goal + 1.0)) * speed,
				yaw: 0.0,
				pitch: 0.0,
			});
		}
	}

	fn execute_ai_ender_dragon(&mut self) -> AiExecutionResult {
		if self.get_mob_data().wander_to.is_none() || self.get_mob_data().wandered_for > 600 {
			let mut rng = rand::rng();

			self.get_mob_data_mut().wander_to =
				Some(BlockPosition { x: rng.random_range(-60..=60), y: rng.random_range(70..=110), z: rng.random_range(-60..=60) });

			self.get_mob_data_mut().wandered_for = 0;
		}

		self.get_mob_data_mut().wandered_for += 1;

		let velocity_towards_goal = EntityPosition::from(self.get_mob_data().wander_to.unwrap()) - self.get_common_entity_data().position;
		let distance_towards_goal = self.get_common_entity_data().position.distance_to(self.get_mob_data().wander_to.unwrap().into());
		if distance_towards_goal < 4.0 {
			self.get_mob_data_mut().wander_to = None;
			return AiExecutionResult::DoNothing;
		} else {
			let speed = 0.5;
			return AiExecutionResult::ApplyVelocity(EntityPosition {
				x: (velocity_towards_goal.x / (distance_towards_goal + 1.0)) * speed,
				y: (velocity_towards_goal.y / (distance_towards_goal + 1.0)) * speed,
				z: (velocity_towards_goal.z / (distance_towards_goal + 1.0)) * speed,
				yaw: 0.0,
				pitch: 0.0,
			});
		}
	}

	fn execute_ai_move_towards_player(
		&mut self,
		players: &[Player],
		dimension: &Dimension,
		block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) -> (AiExecutionResult, Vec<EntityTickOutcome>) {
		let mut player_distances = players
			.iter()
			.filter(|x| x.get_gamemode() == Gamemode::Survival || x.get_gamemode() == Gamemode::Adventure)
			.map(|x| (x, self.get_common_entity_data().position.distance_to(x.get_position())))
			.filter(|x| x.1 < 25.0)
			.collect::<Vec<(&Player, f64)>>();

		player_distances.sort_by(|a, b| a.1.total_cmp(&b.1));
		let closest_player = player_distances.first();

		if let Some(closest_player) = closest_player {
			let ai_move_result = self.ai_move_towards_goal(closest_player.0.get_position(), dimension, block_state_data);
			return (AiExecutionResult::ApplyVelocity(ai_move_result.0), ai_move_result.1);
		} else {
			return (AiExecutionResult::DoNothing, Vec::new());
		}
	}

	fn ai_move_towards_goal(
		&mut self,
		goal: EntityPosition,
		dimension: &Dimension,
		block_states: &HashMap<String, basic_types::blocks::Block>,
	) -> (EntityPosition, Vec<EntityTickOutcome>) {
		let starting_point = BlockPosition::from(self.get_common_entity_data().position);

		let path = if self.get_common_entity_data().current_path.is_empty() || self.get_common_entity_data().current_path_ttl == 0 {
			self.get_common_entity_data_mut().current_path_ttl = crate::PATHFINDING_CACHE_TTL;
			self.ai_calculate_path_towards_goal(goal, dimension, block_states).into_iter().filter(|x| *x != starting_point).collect()
		} else {
			std::mem::take(&mut self.get_common_entity_data_mut().current_path)
		};

		let path: Vec<BlockPosition> = path.into_iter().filter(|x| *x != self.get_common_entity_data().position.into()).collect();

		if path.is_empty() {
			return (EntityPosition::default(), vec![EntityTickOutcome::UpdateDebugDataPathfinding(None)]);
		}

		let last_node = path.last().cloned().unwrap();

		self.get_common_entity_data_mut().current_path = path;

		let speed = 0.075;

		return (
			EntityPosition {
				x: (last_node.x - starting_point.x) as f64 * speed,
				y: if last_node.y > starting_point.y { 1.0 } else { 0.0 },
				z: (last_node.z - starting_point.z) as f64 * speed,
				yaw: 0.0,
				pitch: 0.0,
			},
			Vec::new(),
		);
	}

	fn ai_calculate_path_towards_goal(
		&self,
		goal: EntityPosition,
		dimension: &Dimension,
		block_states: &HashMap<String, basic_types::blocks::Block>,
	) -> Vec<BlockPosition> {
		let goal_block = BlockPosition::from(goal);
		let starting_point = BlockPosition::from(self.get_common_entity_data().position);
		//println!("starting on block: {starting_point:?}");
		let mut open: Vec<(BlockPosition, f64, BlockPosition)> = vec![(starting_point, 0.0, starting_point)]; //own pos, cost, parent pos
		let mut closed: Vec<(BlockPosition, f64, BlockPosition)> = Vec::new(); //own pos, parent pos

		for _ in 0..500 {
			if open.is_empty() {
				//println!("open was empty, aborting");
				break;
			}
			let mut lowest_cost_index = 0;
			let mut lowest_cost = f64::INFINITY;
			for (i, (node, cost, _)) in open.iter().enumerate() {
				let distance_to_goal = EntityPosition::from(*node).distance_to(goal);
				let total_cost = *cost + distance_to_goal;
				if total_cost < lowest_cost {
					lowest_cost = total_cost;
					lowest_cost_index = i;
				}
			}
			let (node, cost, parent) = open.remove(lowest_cost_index);
			//println!("node: {node:?}, cost: {cost}, goal: {goal_block:?}");
			if node == goal_block {
				//println!("reached goal, tracing backwards...");
				let mut current_node = node;
				let mut current_cost = cost;
				let mut current_parent = parent;
				let mut nodes: Vec<(BlockPosition, f64)> = Vec::new();
				loop {
					nodes.push((current_node, current_cost));
					//println!("current_node: {current_node:?} current_parent: {current_parent:?} last_node: {last_node:?}");
					if current_node == starting_point {
						return nodes.into_iter().map(|x| x.0).collect();
					}

					let (next_node, next_cost, next_parent) = closed.iter().find(|(node, _, _)| *node == current_parent).unwrap();
					current_node = *next_node;
					current_cost = *next_cost;
					current_parent = *next_parent;
				}
			}

			closed.push((node, cost, parent));

			let neighbours = [
				BlockPosition { x: node.x - 1, y: node.y, z: node.z - 1 },
				BlockPosition { x: node.x - 1, y: node.y, z: node.z },
				BlockPosition { x: node.x - 1, y: node.y, z: node.z + 1 },
				BlockPosition { x: node.x, y: node.y, z: node.z - 1 },
				BlockPosition { x: node.x, y: node.y, z: node.z + 1 },
				BlockPosition { x: node.x + 1, y: node.y, z: node.z - 1 },
				BlockPosition { x: node.x + 1, y: node.y, z: node.z },
				BlockPosition { x: node.x + 1, y: node.y, z: node.z + 1 },
				BlockPosition { x: node.x - 1, y: node.y + 1, z: node.z - 1 },
				BlockPosition { x: node.x - 1, y: node.y + 1, z: node.z },
				BlockPosition { x: node.x - 1, y: node.y + 1, z: node.z + 1 },
				BlockPosition { x: node.x, y: node.y + 1, z: node.z - 1 },
				BlockPosition { x: node.x, y: node.y + 1, z: node.z + 1 },
				BlockPosition { x: node.x + 1, y: node.y + 1, z: node.z - 1 },
				BlockPosition { x: node.x + 1, y: node.y + 1, z: node.z },
				BlockPosition { x: node.x + 1, y: node.y + 1, z: node.z + 1 },
				BlockPosition { x: node.x - 1, y: node.y - 1, z: node.z - 1 },
				BlockPosition { x: node.x - 1, y: node.y - 1, z: node.z },
				BlockPosition { x: node.x - 1, y: node.y - 1, z: node.z + 1 },
				BlockPosition { x: node.x, y: node.y - 1, z: node.z - 1 },
				BlockPosition { x: node.x, y: node.y - 1, z: node.z + 1 },
				BlockPosition { x: node.x + 1, y: node.y - 1, z: node.z - 1 },
				BlockPosition { x: node.x + 1, y: node.y - 1, z: node.z },
				BlockPosition { x: node.x + 1, y: node.y - 1, z: node.z + 1 },
			];

			for neighbour in neighbours {
				let neighbour_entity_pos = EntityPosition::from(neighbour);

				if self.collides_with_blocks_at(dimension, neighbour_entity_pos, block_states) {
					continue;
				}

				let neighbour_block_floor = dimension.get_block(BlockPosition { y: neighbour.y - 1, ..neighbour });

				let Ok(neighbour_block_floor) = neighbour_block_floor else {
					continue;
				};

				if data::blocks::get_type_from_block_state_id(neighbour_block_floor).has_no_collision_box() {
					continue;
				}

				let Ok(neighbour_block) = dimension.get_block(neighbour) else {
					continue;
				};

				let block_name = data::blocks::get_block_name_from_block_state_id(neighbour_block);
				let penalty = self.get_pathfinding_penalties().into_iter().find(|(name, _)| block_name == *name);
				if penalty.is_some_and(|x| x.1 == -1) {
					continue;
				}

				let cost = cost + 1.0 + f64::from(penalty.unwrap_or_default().1);
				if let Some(node) = closed.iter().find(|x| x.0 == neighbour && x.1 > cost) {
					//We found a lower cost way to get here
					open.push((neighbour, cost, node.0));
				} else if !open.iter().any(|x| x.0 == neighbour && x.1 >= cost) {
					if closed.iter().any(|x| x.0 == neighbour) {
						continue;
					}

					open.push((neighbour, cost, node));
				}
			}
		}

		return Vec::new();
	}

	fn get_pathfinding_penalties(&self) -> Vec<(&'static str, i8)> {
		return vec![
			("minecraft:powdered_snow", -1),
			("minecraft:lava", -1),
			("minecraft:rail", -1),
			("minecraft:cactus", -1),
			("minecraft:sweet_berry_bush", -1),
			("minecraft:water", 8),
			("minecraft:fire", 16),
		];
	}

	fn to_nbt_extras(&self) -> Vec<NbtTag>;

	fn to_spawn_entity_packet(&self) -> crate::packets::clientbound::play::SpawnEntity {
		return crate::packets::clientbound::play::SpawnEntity {
			entity_id: self.get_common_entity_data().entity_id,
			entity_uuid: self.get_common_entity_data().uuid,
			entity_type: self.get_type(),
			x: self.get_common_entity_data().position.x,
			y: self.get_common_entity_data().position.y,
			z: self.get_common_entity_data().position.z,
			pitch: self.get_pitch_u8(),
			yaw: self.get_yaw_u8(),
			head_yaw: 0,
			data: 0,
			velocity_x: 0,
			velocity_y: 0,
			velocity_z: 0,
		};
	}

	fn get_yaw_u8(&self) -> u8 {
		return if self.get_common_entity_data().position.yaw < 0.0 {
			(((self.get_common_entity_data().position.yaw / 90.0) * 64.0) + 256.0) as u8
		} else {
			((self.get_common_entity_data().position.yaw / 90.0) * 64.0) as u8
		};
	}

	fn get_pitch_u8(&self) -> u8 {
		return if self.get_common_entity_data().position.pitch < 0.0 {
			(((self.get_common_entity_data().position.pitch / 90.0) * 64.0) + 256.0) as u8
		} else {
			((self.get_common_entity_data().position.pitch / 90.0) * 64.0) as u8
		};
	}

	fn damage(&mut self, damage: f32, packet_sender: &PacketSender, players: &[Player]) {
		if self.is_mob() {
			let entity_id = self.get_common_entity_data().entity_id;
			let mob_data = self.get_mob_data_mut();

			mob_data.health -= damage;
			mob_data.hurt_time = 10;
			mob_data.hurt_by_timestamp = mob_data.alive_for_ticks;

			let entity_metadata_packet = crate::packets::clientbound::play::SetEntityMetadata {
				entity_id,
				metadata: vec![crate::packets::clientbound::play::EntityMetadata {
					index: 9,
					value: crate::packets::clientbound::play::EntityMetadataValue::Float(mob_data.health),
				}],
			};

			let hurt_animation_packet =
				crate::packets::clientbound::play::HurtAnimation { entity_id: self.get_common_entity_data().entity_id, yaw: 0.0 };
			//TODO: should only send to players in same dimension
			packet_sender.send_packet_to_everyone(players, crate::packets::clientbound::play::HurtAnimation::PACKET_ID, hurt_animation_packet);
			packet_sender.send_packet_to_everyone(
				players,
				crate::packets::clientbound::play::SetEntityMetadata::PACKET_ID,
				entity_metadata_packet,
			);
		}
	}

	fn is_in_liquid(&self, dimension: &Dimension) -> bool {
		let block_at_pos = dimension.get_block(self.get_block_position()).unwrap_or_default();
		return data::blocks::get_type_from_block_state_id(block_at_pos) == basic_types::blocks::Type::Liquid;
	}

	fn is_in_fall_damage_resetting_block(&self, dimension: &Dimension) -> bool {
		let block_at_pos = dimension.get_block(self.get_block_position()).unwrap_or_default();
		let block_name_at_pos = data::blocks::get_block_name_from_block_state_id(block_at_pos);
		if self.is_in_liquid(dimension) {
			return true;
		}
		//this is too performance costly due to the data::tags::get_block() call
		//let is_in_fall_damage_resetting = data::tags::get_block().get("fall_damage_resetting").unwrap().contains(&block_name_at_pos);
		let is_in_fall_damage_resetting = [
			"minecraft:cave_vines",
			"minecraft:cave_vines_plant",
			"minecraft:cobweb",
			"minecraft:ladder",
			"minecraft:scaffolding",
			"minecraft:sweet_berry_bush",
			"minecraft:twisting_vines",
			"minecraft:twisting_vines_plant",
			"minecraft:vine",
			"minecraft:weeping_vines",
			"minecraft:weeping_vines_plant",
		]
		.contains(&block_name_at_pos);

		if is_in_fall_damage_resetting {
			return true;
		}

		return false;
	}

	fn get_block_position(&self) -> BlockPosition {
		let position = self.get_common_entity_data().position;
		let x = if position.x < 0.0 { position.x as i32 - 1 } else { position.x as i32 };
		let z = if position.z < 0.0 { position.z as i32 - 1 } else { position.z as i32 };
		return BlockPosition { x, y: self.get_common_entity_data().position.y as i16, z };
	}

	//returns true if feeding was successfull, to signal to caller that players inventory needs updating
	fn feed(&mut self, _held_item: &Slot, _packet_sender: &PacketSender, _players_clone: &[Player], _dimension_name: &str) -> bool {
		return false;
	}

	fn interact(
		&mut self,
		_held_item: &Slot,
		_dimension: &mut Dimension,
		_players_clone: &[Player],
		_players: &mut [Player],
		_player_uuid: u128,
		_packet_sender: &PacketSender,
		_entity_id_manager: &EntityIdManager,
		_block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) -> Vec<EntityTickOutcome> {
		return Vec::new();
	}

	fn resend_metadata_to_players(&self, players_clone: &[Player], packet_sender: &PacketSender, dimension_name: &str) {
		let metadata_packet = crate::packets::clientbound::play::SetEntityMetadata {
			entity_id: self.get_common_entity_data().entity_id,
			metadata: self.get_metadata(),
		};

		packet_sender.send_packet_to_everyone_in_dimension(
			players_clone,
			dimension_name,
			crate::packets::clientbound::play::SetEntityMetadata::PACKET_ID,
			metadata_packet,
		);
	}

	fn change_dimension(
		&mut self,
		_new_dimension_name: &str,
		_players_clone: &[Player],
		_dimension: &mut Dimension,
		_packet_sender: &PacketSender,
		_position: BlockPosition,
		_block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) {
		return;
	}

	fn can_see_player(&self, player: &Player, dimension: &Dimension, block_states: &HashMap<String, basic_types::blocks::Block>) -> bool {
		let starting_point =
			EntityPosition { y: self.get_common_entity_data().position.y + self.get_eye_height(), ..self.get_common_entity_data().position };
		let target_point = EntityPosition {
			y: player.get_common_entity_data().position.y + player.get_eye_height(),
			..player.get_common_entity_data().position
		};

		return starting_point
			.calculate_line_positions_to(target_point)
			.into_iter()
			.find(|x| {
				block::get_collision_shape(dimension.get_block(BlockPosition::from(*x)).unwrap_or_default(), BlockPosition::from(*x), block_states)
					.collides_with(&CollisionShape::new_from_cuboid(Cuboid { x1: -0.1, y1: -0.1, z1: -0.1, x2: 0.1, y2: 0.1, z2: 0.1 }, *x))
			})
			.is_none();
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	mod ai_move_towards_goal {
		use super::*;

		#[test]
		fn default_chunk_towards_pos_x() {
			let crate::Entity::Creeper(mut creeper) = entity::new(
				"minecraft:creeper",
				CommonEntity { position: EntityPosition { x: 0.0, y: 16.0, z: 0.0, yaw: 0.0, pitch: 0.0 }, ..Default::default() },
				NbtListTag::default(),
			)
			.unwrap() else {
				panic!("");
			};
			let dimension = Dimension::new("oxide:test");
			let goal = EntityPosition { x: 10.0, y: 16.0, z: 0.0, yaw: 0.0, pitch: 0.0 };

			let res = creeper.ai_move_towards_goal(goal, &dimension, &data::blocks::get_blocks());
			println!("{res:?}");
			assert!(res.0.x > 0.07 && res.0.x < 0.08);
		}

		#[test]
		fn default_chunk_towards_neg_x() {
			let crate::Entity::Creeper(mut creeper) = entity::new(
				"minecraft:creeper",
				CommonEntity { position: EntityPosition { x: 0.0, y: 16.0, z: 0.0, yaw: 0.0, pitch: 0.0 }, ..Default::default() },
				NbtListTag::default(),
			)
			.unwrap() else {
				panic!("");
			};
			let dimension = Dimension::new("oxide:test");
			let goal = EntityPosition { x: -10.0, y: 16.0, z: 0.0, yaw: 0.0, pitch: 0.0 };

			let res = creeper.ai_move_towards_goal(goal, &dimension, &data::blocks::get_blocks());
			println!("{res:?}");
			assert!(res.0.x < -0.07 && res.0.x > -0.08);
		}

		#[test]
		fn default_chunk_towards_pos_z() {
			let crate::Entity::Creeper(mut creeper) = entity::new(
				"minecraft:creeper",
				CommonEntity { position: EntityPosition { x: 0.0, y: 16.0, z: 0.0, yaw: 0.0, pitch: 0.0 }, ..Default::default() },
				NbtListTag::default(),
			)
			.unwrap() else {
				panic!("");
			};
			let dimension = Dimension::new("oxide:test");
			let goal = EntityPosition { x: 0.0, y: 16.0, z: 10.0, yaw: 0.0, pitch: 0.0 };

			let res = creeper.ai_move_towards_goal(goal, &dimension, &data::blocks::get_blocks());
			println!("{res:?}");
			assert!(res.0.z > 0.07 && res.0.z < 0.08);
		}

		#[test]
		fn default_chunk_towards_neg_z() {
			let crate::Entity::Creeper(mut creeper) = entity::new(
				"minecraft:creeper",
				CommonEntity { position: EntityPosition { x: 0.0, y: 16.0, z: 0.0, yaw: 0.0, pitch: 0.0 }, ..Default::default() },
				NbtListTag::default(),
			)
			.unwrap() else {
				panic!("");
			};
			let dimension = Dimension::new("oxide:test");
			let goal = EntityPosition { x: 0.0, y: 16.0, z: -10.0, yaw: 0.0, pitch: 0.0 };

			let res = creeper.ai_move_towards_goal(goal, &dimension, &data::blocks::get_blocks());
			println!("{res:?}");
			assert!(res.0.z < -0.07 && res.0.z > -0.08);
		}
		#[test]
		fn default_chunk_towards_pos_x_and_z() {
			let crate::Entity::Creeper(mut creeper) = entity::new(
				"minecraft:creeper",
				CommonEntity { position: EntityPosition { x: 0.0, y: 16.0, z: 0.0, yaw: 0.0, pitch: 0.0 }, ..Default::default() },
				NbtListTag::default(),
			)
			.unwrap() else {
				panic!("");
			};
			let dimension = Dimension::new("oxide:test");
			let goal = EntityPosition { x: 10.0, y: 16.0, z: 10.0, yaw: 0.0, pitch: 0.0 };

			let res = creeper.ai_move_towards_goal(goal, &dimension, &data::blocks::get_blocks());
			println!("{res:?}");
			assert!(res.0.x > 0.07 && res.0.x < 0.08);
			assert!(res.0.z > 0.07 && res.0.z < 0.08);
		}

		#[test]
		fn obstacle_towards_pos_x() {
			let crate::Entity::Creeper(mut creeper) = entity::new(
				"minecraft:creeper",
				CommonEntity { position: EntityPosition { x: 0.0, y: 16.0, z: 0.0, yaw: 0.0, pitch: 0.0 }, ..Default::default() },
				NbtListTag::default(),
			)
			.unwrap() else {
				panic!("");
			};

			let mut dimension = Dimension::new("oxide:test");
			dimension.overwrite_block(BlockPosition { x: 1, y: 16, z: 0 }, 1).unwrap();

			let goal = EntityPosition { x: 10.0, y: 16.0, z: 0.0, yaw: 0.0, pitch: 0.0 };

			let res = creeper.ai_move_towards_goal(goal, &dimension, &data::blocks::get_blocks());
			println!("{res:?}");
			assert!(res.0.x < 0.1);
			assert!((res.0.z > 0.07 && res.0.z < 0.08) || (res.0.z < -0.07 && res.0.z > -0.08));
		}

		#[test]
		fn labyrinth() {
			let crate::Entity::Creeper(mut creeper) = entity::new(
				"minecraft:creeper",
				CommonEntity {
					position: EntityPosition {
						x: OBSTACLE_COURSE_START.x as f64 + 0.5,
						y: OBSTACLE_COURSE_START.y as f64,
						z: OBSTACLE_COURSE_START.z as f64 + 0.5,
						yaw: 0.0,
						pitch: 0.0,
					},
					..Default::default()
				},
				NbtListTag::default(),
			)
			.unwrap() else {
				panic!("");
			};
			let mut dimension = Dimension::new("oxide:test");
			for block in OBSTACLE_COURSE_BLOCKS {
				dimension.overwrite_block(block, 1).unwrap();
				dimension.overwrite_block(BlockPosition { y: block.y + 1, ..block }, 1).unwrap();
			}

			let goal = EntityPosition {
				x: OBSTACLE_COURSE_GOAL.x as f64,
				y: OBSTACLE_COURSE_GOAL.y as f64,
				z: OBSTACLE_COURSE_GOAL.z as f64,
				yaw: 0.0,
				pitch: 0.0,
			};

			let mut reached_goal = false;
			for _ in 0..1000 {
				let res = creeper.ai_move_towards_goal(goal, &dimension, &data::blocks::get_blocks());
				creeper.get_common_entity_data_mut().position += res.0;

				if BlockPosition::from(creeper.get_common_entity_data().position) == BlockPosition::from(goal) {
					reached_goal = true;
					break;
				}
			}

			assert!(reached_goal);
		}

		const OBSTACLE_COURSE_START: BlockPosition = BlockPosition { x: 0, y: 16, z: 0 };
		const OBSTACLE_COURSE_GOAL: BlockPosition = BlockPosition { x: -9, y: 16, z: -11 };
		#[rustfmt::skip]
		const OBSTACLE_COURSE_BLOCKS: [BlockPosition; 216] = [
      BlockPosition {x: -6, y: 16, z: -17},
      BlockPosition {x: -5, y: 16, z: -17},
      BlockPosition {x: -4, y: 16, z: -17},
      BlockPosition {x: -14, y: 16, z: -16},
      BlockPosition {x: -13, y: 16, z: -16},
      BlockPosition {x: -12, y: 16, z: -16},
      BlockPosition {x: -11, y: 16, z: -16},
      BlockPosition {x: -10, y: 16, z: -16},
      BlockPosition {x: -9, y: 16, z: -16},
      BlockPosition {x: -8, y: 16, z: -16},
      BlockPosition {x: -7, y: 16, z: -16},
      BlockPosition {x: -6, y: 16, z: -16},
      BlockPosition {x: -4, y: 16, z: -16},
      BlockPosition {x: -15, y: 16, z: -15},
      BlockPosition {x: -14, y: 16, z: -15},
      BlockPosition {x: -4, y: 16, z: -15},
      BlockPosition {x: -3, y: 16, z: -15},
      BlockPosition {x: -15, y: 16, z: -14},
      BlockPosition {x: -12, y: 16, z: -14},
      BlockPosition {x: -11, y: 16, z: -14},
      BlockPosition {x: -10, y: 16, z: -14},
      BlockPosition {x: -9, y: 16, z: -14},
      BlockPosition {x: -8, y: 16, z: -14},
      BlockPosition {x: -7, y: 16, z: -14},
      BlockPosition {x: -6, y: 16, z: -14},
      BlockPosition {x: -3, y: 16, z: -14},
      BlockPosition {x: -3, y: 16, z: -14},
      BlockPosition {x: -17, y: 16, z: -13},
      BlockPosition {x: -16, y: 16, z: -13},
      BlockPosition {x: -15, y: 16, z: -13},
      BlockPosition {x: -13, y: 16, z: -13},
      BlockPosition {x: -12, y: 16, z: -13},
      BlockPosition {x: -6, y: 16, z: -13},
      BlockPosition {x: -5, y: 16, z: -13},
      BlockPosition {x: -3, y: 16, z: -13},
      BlockPosition {x: -2, y: 16, z: -13},
      BlockPosition {x: -1, y: 16, z: -13},
      BlockPosition {x: 0, y: 16, z: -13},
      BlockPosition {x: 1, y: 16, z: -13},
      BlockPosition {x: 2, y: 16, z: -13},
      BlockPosition {x: 3, y: 16, z: -13},
      BlockPosition {x: 4, y: 16, z: -13},
      BlockPosition {x: 5, y: 16, z: -13},
      BlockPosition {x: 6, y: 16, z: -13},
      BlockPosition {x: 7, y: 16, z: -13},
      BlockPosition {x: 8, y: 16, z: -13},
      BlockPosition {x: 9, y: 16, z: -13},
      BlockPosition {x: -17, y: 16, z: -12},
      BlockPosition {x: -15, y: 16, z: -12},
      BlockPosition {x: -13, y: 16, z: -12},
      BlockPosition {x: -12, y: 16, z: -12},
      BlockPosition {x: -10, y: 16, z: -12},
      BlockPosition {x: -8, y: 16, z: -12},
      BlockPosition {x: -5, y: 16, z: -12},
      BlockPosition {x: 6, y: 16, z: -12},
      BlockPosition {x: 9, y: 16, z: -12},
      BlockPosition {x: -17, y: 16, z: -11},
      BlockPosition {x: -10, y: 16, z: -11},
      BlockPosition {x: -8, y: 16, z: -11},
      BlockPosition {x: -5, y: 16, z: -11},
      BlockPosition {x: -4, y: 16, z: -11},
      BlockPosition {x: -2, y: 16, z: -11},
      BlockPosition {x: -1, y: 16, z: -11},
      BlockPosition {x: 0, y: 16, z: -11},
      BlockPosition {x: 1, y: 16, z: -11},
      BlockPosition {x: 2, y: 16, z: -11},
      BlockPosition {x: 3, y: 16, z: -11},
      BlockPosition {x: 4, y: 16, z: -11},
      BlockPosition {x: 6, y: 16, z: -11},
      BlockPosition {x: 7, y: 16, z: -11},
      BlockPosition {x: 9, y: 16, z: -11},
      BlockPosition {x: -17, y: 16, z: -10},
      BlockPosition {x: -15, y: 16, z: -10},
      BlockPosition {x: -14, y: 16, z: -10},
      BlockPosition {x: -13, y: 16, z: -10},
      BlockPosition {x: -12, y: 16, z: -10},
      BlockPosition {x: -10, y: 16, z: -10},
      BlockPosition {x: -9, y: 16, z: -10},
      BlockPosition {x: -8, y: 16, z: -10},
      BlockPosition {x: -5, y: 16, z: -10},
      BlockPosition {x: -2, y: 16, z: -10},
      BlockPosition {x: 9, y: 16, z: -10},
      BlockPosition {x: -17, y: 16, z: -9},
      BlockPosition {x: -5, y: 16, z: -9},
      BlockPosition {x: -4, y: 16, z: -9},
      BlockPosition {x: -3, y: 16, z: -9},
      BlockPosition {x: -2, y: 16, z: -9},
      BlockPosition {x: 6, y: 16, z: -9},
      BlockPosition {x: 9, y: 16, z: -9},
      BlockPosition {x: -17, y: 16, z: -8},
      BlockPosition {x: -16, y: 16, z: -8},
      BlockPosition {x: -15, y: 16, z: -8},
      BlockPosition {x: -14, y: 16, z: -8},
      BlockPosition {x: -13, y: 16, z: -8},
      BlockPosition {x: -12, y: 16, z: -8},
      BlockPosition {x: -11, y: 16, z: -8},
      BlockPosition {x: -10, y: 16, z: -8},
      BlockPosition {x: -9, y: 16, z: -8},
      BlockPosition {x: -8, y: 16, z: -8},
      BlockPosition {x: -7, y: 16, z: -8},
      BlockPosition {x: -6, y: 16, z: -8},
      BlockPosition {x: -5, y: 16, z: -8},
      BlockPosition {x: -2, y: 16, z: -8},
      BlockPosition {x: 0, y: 16, z: -8},
      BlockPosition {x: 1, y: 16, z: -8},
      BlockPosition {x: 2, y: 16, z: -8},
      BlockPosition {x: 3, y: 16, z: -8},
      BlockPosition {x: 4, y: 16, z: -8},
      BlockPosition {x: 6, y: 16, z: -8},
      BlockPosition {x: 7, y: 16, z: -8},
      BlockPosition {x: 9, y: 16, z: -8},
      BlockPosition {x: -5, y: 16, z: -7},
      BlockPosition {x: -4, y: 16, z: -7},
      BlockPosition {x: -2, y: 16, z: -7},
      BlockPosition {x: 0, y: 16, z: -7},
      BlockPosition {x: 4, y: 16, z: -7},
      BlockPosition {x: 6, y: 16, z: -7},
      BlockPosition {x: 9, y: 16, z: -7},
      BlockPosition {x: -5, y: 16, z: -6},
      BlockPosition {x: -4, y: 16, z: -6},
      BlockPosition {x: -2, y: 16, z: -6},
      BlockPosition {x: -1, y: 16, z: -6},
      BlockPosition {x: 0, y: 16, z: -6},
      BlockPosition {x: 1, y: 16, z: -6},
      BlockPosition {x: 2, y: 16, z: -6},
      BlockPosition {x: 4, y: 16, z: -6},
      BlockPosition {x: 6, y: 16, z: -6},
      BlockPosition {x: 8, y: 16, z: -6},
      BlockPosition {x: 9, y: 16, z: -6},
      BlockPosition {x: -5, y: 16, z: -5},
      BlockPosition {x: -4, y: 16, z: -5},
      BlockPosition {x: -2, y: 16, z: -5},
      BlockPosition {x: -1, y: 16, z: -5},
      BlockPosition {x: 6, y: 16, z: -5},
      BlockPosition {x: 9, y: 16, z: -5},
      BlockPosition {x: -5, y: 16, z: -4},
      BlockPosition {x: -2, y: 16, z: -4},
      BlockPosition {x: -1, y: 16, z: -4},
      BlockPosition {x: 1, y: 16, z: -4},
      BlockPosition {x: 3, y: 16, z: -4},
      BlockPosition {x: 4, y: 16, z: -4},
      BlockPosition {x: 5, y: 16, z: -4},
      BlockPosition {x: 6, y: 16, z: -4},
      BlockPosition {x: 7, y: 16, z: -4},
      BlockPosition {x: 10, y: 16, z: -4},
      BlockPosition {x: 11, y: 16, z: -4},
      BlockPosition {x: -5, y: 16, z: -3},
      BlockPosition {x: -5, y: 16, z: -3},
      BlockPosition {x: -3, y: 16, z: -3},
      BlockPosition {x: -2, y: 16, z: -3},
      BlockPosition {x: -1, y: 16, z: -3},
      BlockPosition {x: 1, y: 16, z: -3},
      BlockPosition {x: 2, y: 16, z: -3},
      BlockPosition {x: 3, y: 16, z: -3},
      BlockPosition {x: 7, y: 16, z: -3},
      BlockPosition {x: 8, y: 16, z: -3},
      BlockPosition {x: 11, y: 16, z: -3},
      BlockPosition {x: -5, y: 16, z: -2},
      BlockPosition {x: -2, y: 16, z: -2},
      BlockPosition {x: 8, y: 16, z: -2},
      BlockPosition {x: 9, y: 16, z: -2},
      BlockPosition {x: 11, y: 16, z: -2},
      BlockPosition {x: -5, y: 16, z: -1},
      BlockPosition {x: -1, y: 16, z: -1},
      BlockPosition {x: 0, y: 16, z: -1},
      BlockPosition {x: 1, y: 16, z: -1},
      BlockPosition {x: 3, y: 16, z: -1},
      BlockPosition {x: 4, y: 16, z: -1},
      BlockPosition {x: 6, y: 16, z: -1},
      BlockPosition {x: 9, y: 16, z: -1},
      BlockPosition {x: 11, y: 16, z: -1},
      BlockPosition {x: -5, y: 16, z: 0},
      BlockPosition {x: -4, y: 16, z: 0},
      BlockPosition {x: -3, y: 16, z: 0},
      BlockPosition {x: -1, y: 16, z: 0},
      BlockPosition {x: 1, y: 16, z: 0},
      BlockPosition {x: 6, y: 16, z: 0},
      BlockPosition {x: 7, y: 16, z: 0},
      BlockPosition {x: 11, y: 16, z: 0},
      BlockPosition {x: -3, y: 16, z: 1},
      BlockPosition {x: -1, y: 16, z: 1},
      BlockPosition {x: 1, y: 16, z: 1},
      BlockPosition {x: 3, y: 16, z: 1},
      BlockPosition {x: 4, y: 16, z: 1},
      BlockPosition {x: 5, y: 16, z: 1},
      BlockPosition {x: 6, y: 16, z: 1},
      BlockPosition {x: 7, y: 16, z: 1},
      BlockPosition {x: 8, y: 16, z: 1},
      BlockPosition {x: 9, y: 16, z: 1},
      BlockPosition {x: 10, y: 16, z: 1},
      BlockPosition {x: 11, y: 16, z: 1},
      BlockPosition {x: -3, y: 16, z: 2},
      BlockPosition {x: 3, y: 16, z: 2},
      BlockPosition {x: -3, y: 16, z: 3},
      BlockPosition {x: -1, y: 16, z: 3},
      BlockPosition {x: 0, y: 16, z: 3},
      BlockPosition {x: 1, y: 16, z: 3},
      BlockPosition {x: 2, y: 16, z: 3},
      BlockPosition {x: 3, y: 16, z: 3},
      BlockPosition {x: -3, y: 16, z: 4},
      BlockPosition {x: 3, y: 16, z: 4},
      BlockPosition {x: -3, y: 16, z: 5},
      BlockPosition {x: -2, y: 16, z: 5},
      BlockPosition {x: -1, y: 16, z: 5},
      BlockPosition {x: 0, y: 16, z: 5},
      BlockPosition {x: 1, y: 16, z: 5},
      BlockPosition {x: 3, y: 16, z: 5},
      BlockPosition {x: -3, y: 16, z: 6},
      BlockPosition {x: 3, y: 16, z: 6},
      BlockPosition {x: -3, y: 16, z: 7},
      BlockPosition {x: -2, y: 16, z: 7},
      BlockPosition {x: -1, y: 16, z: 7},
      BlockPosition {x: 0, y: 16, z: 7},
      BlockPosition {x: 1, y: 16, z: 7},
      BlockPosition {x: 2, y: 16, z: 7},
      BlockPosition {x: 3, y: 16, z: 7},
  	];
	}
}
