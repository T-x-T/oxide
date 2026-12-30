use lib::packets::serverbound::play::Interact;

use super::*;

pub fn process(peer_addr: SocketAddr, parsed_packet: Interact, game: Arc<Game>, players_clone: &[Player]) {
	let players = game.players.lock().unwrap();
	let world = game.world.lock().unwrap();

	if players.iter().find(|x| x.get_common_entity_data().entity_id == parsed_packet.entity_id).is_some() {
		target_is_player(parsed_packet, game.clone(), players, players_clone, peer_addr);
	} else {
		target_is_entity(parsed_packet, game.clone(), world, players, peer_addr, players_clone);
	}
}

fn target_is_player(
	parsed_packet: Interact,
	game: Arc<Game>,
	mut players: std::sync::MutexGuard<Vec<Player>>,
	players_clone: &[Player],
	peer_addr: SocketAddr,
) {
	let Some(target_player) = players.iter_mut().find(|x| x.get_common_entity_data().entity_id == parsed_packet.entity_id) else {
		return;
	};
	let Some(source_player) = players_clone.iter().find(|x| x.peer_socket_address == peer_addr) else {
		return;
	};

	let held_item = source_player.get_held_item(true);

	if parsed_packet.interact_type == 1 {
		//attack
		let damage = if !held_item.is_empty() { get_attack_damage(held_item.get_item_name()) } else { 1 } as f32;
		target_player.damage(damage, &game.packet_sender, players_clone);
	}
}

// --------------
//  WARNING! Does std::mem::take on world.dimensions and dimension.entities!
//  This needs to be put back before function returns, otherwise chaos ensues
//  (Yes this is probably stupid, but its just a quick hack I swear)
// --------------

fn target_is_entity(
	parsed_packet: Interact,
	game: Arc<Game>,
	mut world: std::sync::MutexGuard<World>,
	mut players: std::sync::MutexGuard<Vec<Player>>,
	peer_addr: SocketAddr,
	players_clone: &[Player],
) {
	let mut dimensions = std::mem::take(&mut world.dimensions);
	let player = players_clone.iter().find(|x| x.peer_socket_address == peer_addr).unwrap();
	let dimension = dimensions.get_mut(player.get_dimension()).unwrap();

	let mut entities = std::mem::take(&mut dimension.entities);

	let held_item = player.get_held_item(true);

	let Some(entity) = entities.iter_mut().find(|x| {
		x.get_common_entity_data().entity_id == parsed_packet.entity_id
			|| (x.get_type_string() == "minecraft:ender_dragon" //enderdragons have 8 additional entity IDs for their individual hitboxes
				&& (x.get_common_entity_data().entity_id == parsed_packet.entity_id - 1
			|| x.get_common_entity_data().entity_id == parsed_packet.entity_id - 2
			|| x.get_common_entity_data().entity_id == parsed_packet.entity_id - 3
			|| x.get_common_entity_data().entity_id == parsed_packet.entity_id - 4
			|| x.get_common_entity_data().entity_id == parsed_packet.entity_id - 5
			|| x.get_common_entity_data().entity_id == parsed_packet.entity_id - 6
			|| x.get_common_entity_data().entity_id == parsed_packet.entity_id - 7
			|| x.get_common_entity_data().entity_id == parsed_packet.entity_id - 8))
	}) else {
		dimension.entities = entities;
		world.dimensions = dimensions;
		return;
	};

	if parsed_packet.interact_type == 1 {
		//Attack

		if entity.is_mob() {
			let damage = if !held_item.is_empty() { get_attack_damage(held_item.get_item_name()) } else { 1 } as f32;

			let mob_data = entity.get_mob_data_mut();

			if mob_data.hurt_time > 0 {
				dimension.entities = entities;
				world.dimensions = dimensions;
				return;
			}

			entity.damage(damage, &game.packet_sender, &players);

			let entity_data = entity.get_common_entity_data_mut();
			entity_data.velocity.y += 0.05;

			let horizontal_velocity = 0.05;
			match player.get_looking_cardinal_direction() {
				CardinalDirection::North => entity_data.velocity.z -= horizontal_velocity,
				CardinalDirection::East => entity_data.velocity.x += horizontal_velocity,
				CardinalDirection::South => entity_data.velocity.z += horizontal_velocity,
				CardinalDirection::West => entity_data.velocity.x -= horizontal_velocity,
			};
		} else if entity.get_type_string() == "minecraft:end_crystal" {
			let uuid = entity.get_common_entity_data().uuid;
			let entity_id = entity.get_common_entity_data().entity_id;
			let position = entity.get_common_entity_data().position;
			entities.retain(|x| x.get_common_entity_data().uuid != uuid);

			game.packet_sender.send_packet_to_everyone_in_dimension(
				players_clone,
				&dimension.name,
				lib::packets::clientbound::play::RemoveEntities::PACKET_ID,
				lib::packets::clientbound::play::RemoveEntities { entity_ids: vec![entity_id] },
			);

			let explosion_packet = lib::packets::clientbound::play::Explosion {
				x: position.x,
				y: position.y,
				z: position.z,
				radius: 2.0,
				block_count: 64,
				player_delta_velocity: None,
				particle_id: 23,
				particle_data: (),
				sound: 616,
			};

			players
				.iter_mut()
				.filter(|x| x.get_gamemode() == Gamemode::Survival || x.get_gamemode() == Gamemode::Adventure)
				.filter(|x| x.get_position().distance_to(position) < 2.5)
				.for_each(|x| x.damage(20.0, &game.packet_sender, players_clone));

			game.packet_sender.send_packet_to_everyone_in_dimension(
				players_clone,
				&dimension.name,
				lib::packets::clientbound::play::Explosion::PACKET_ID,
				explosion_packet,
			);
		}
	} else if parsed_packet.interact_type == 0 {
		//interact
		let held_item = player.get_held_item(true);
		if !held_item.is_empty() {
			let success = entity.feed(held_item, &game.packet_sender, players_clone, &dimension.name);
			if success {
				let mut held_item = held_item.clone();
				held_item.subtract_count_mut(1).unwrap();
				let player = players.iter_mut().find(|x| x.peer_socket_address == peer_addr).unwrap();
				player.set_selected_inventory_slot(held_item, players_clone, &game.packet_sender);
			}
		}

		let res = entity.interact(
			held_item,
			dimension,
			players_clone,
			&mut players,
			player.get_common_entity_data().uuid,
			&game.packet_sender,
			&game.entity_id_manager,
			&game.block_state_data,
		);

		let entity_id = entity.get_common_entity_data().entity_id;
		let dimension_name = dimension.name.clone();

		dimension.entities = entities;
		world.dimensions = dimensions;

		drop(world);
		drop(players);

		let mut world = game.world.lock().unwrap();
		let dimension = world.dimensions.get_mut(&dimension_name).unwrap();

		packet_handler_actions::process_entity_tick_outcome::process(
			res.into_iter().map(|x| (entity_id, x)).collect(),
			game.clone(),
			players_clone,
			dimension,
		);

		return;
	} else {
		//interact at
	}

	dimension.entities = entities;
	world.dimensions = dimensions;
}

//TODO: move to data::items at some point
fn get_attack_damage(item: &str) -> u8 {
	return match item {
		"minecraft:wooden_sword" => 4,
		"minecraft:stone_sword" => 5,
		"minecraft:copper_sword" => 5,
		"minecraft:iron_sword" => 5,
		"minecraft:golden_sword" => 4,
		"minecraft:diamond_sword" => 7,
		"minecraft:netherite_sword" => 8,
		"minecraft:wooden_axe" => 7,
		"minecraft:stone_axe" => 9,
		"minecraft:copper_axe" => 9,
		"minecraft:iron_axe" => 9,
		"minecraft:golden_axe" => 7,
		"minecraft:diamond_axe" => 9,
		"minecraft:netherite_axe" => 10,
		_ => 1,
	};
}
