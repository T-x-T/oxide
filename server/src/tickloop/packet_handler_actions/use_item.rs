use rand::{Rng, rng};

use super::*;

pub fn process(peer_addr: SocketAddr, players_clone: &[Player], _parsed_packet: lib::packets::serverbound::play::UseItem, game: Arc<Game>) {
	let mut players = game.players.lock().unwrap();
	let mut world = game.world.lock().unwrap();
	let player = players.iter_mut().find(|x| x.peer_socket_address == peer_addr).unwrap();

	let held_item = player.get_held_item(true);

	let dimension = world.dimensions.get_mut(player.get_dimension()).unwrap();
	if !held_item.is_empty() && held_item.get_item_name() == "minecraft:egg" {
		let mut rng = rng();
		if rng.random_ratio(1, 8) {
			let chicken = lib::entity::Chicken {
				common: CommonEntity {
					position: player.get_position(),
					velocity: EntityPosition::default(),
					uuid: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros(), //TODO: add proper UUID,
					entity_id: game.entity_id_manager.get_new(),
					..Default::default()
				},
				mob: CommonMob { health: 20.0, ..Default::default() },
				breedable_mob: BreedableMob { age: -lib::MOB_GROW_UP_TICKS, ..Default::default() },
			};

			let summon_packet = chicken.to_spawn_entity_packet();

			game.packet_sender.send_packet_to_everyone_in_dimension(
				&players,
				&dimension.name,
				lib::packets::clientbound::play::SpawnEntity::PACKET_ID,
				summon_packet,
			);

			chicken.resend_metadata_to_players(&players, &game.packet_sender, &dimension.name);

			dimension.add_entity(Entity::Chicken(chicken));
		}
	} else if !held_item.is_empty() && held_item.get_item_name() == "minecraft:ender_eye" {
		let closest_stronghold: EntityPosition = lib::STRONGHOLD_LOCATIONS
			.iter()
			.map(|x| (*x, EntityPosition::from(*x).distance_to(player.get_position())))
			.min_by_key(|x| x.1 as i32)
			.unwrap()
			.0
			.into();
		let direction = closest_stronghold - player.get_position();
		let normalized_direction = direction / closest_stronghold.distance_to(player.get_position());
		let direction_with_speed = normalized_direction * 1.5;
		let direction_with_angle = EntityPosition { y: direction_with_speed.y + 0.45, ..direction_with_speed };
		let eye_of_ender = lib::entity::EyeOfEnder {
			common: CommonEntity {
				position: player.get_position(),
				velocity: direction_with_angle,
				uuid: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros(), //TODO: add proper UUID,
				entity_id: game.entity_id_manager.get_new(),
				..Default::default()
			},
			destroy_in_ticks: lib::entity::eye_of_ender::LIFETIME_TICKS,
		};

		let summon_packet = eye_of_ender.to_spawn_entity_packet();

		game.packet_sender.send_packet_to_everyone_in_dimension(
			players_clone,
			&dimension.name,
			lib::packets::clientbound::play::SpawnEntity::PACKET_ID,
			summon_packet,
		);

		eye_of_ender.resend_metadata_to_players(players_clone, &game.packet_sender, &dimension.name);
		dimension.add_entity(Entity::EyeOfEnder(eye_of_ender));

		let mut inventory = player.get_inventory().clone();
		inventory.iter_mut().find(|x| !x.is_empty() && x.get_item_name() == "minecraft:ender_eye").unwrap().subtract_count_mut(1).unwrap();
		player.set_inventory_and_inform_client(inventory, players_clone, &game.packet_sender);
	} else {
		player.eat();
	}
}
