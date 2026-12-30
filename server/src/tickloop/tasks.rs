use super::*;

pub fn process(game: Arc<Game>, players_clone: &[Player]) {
	let mut world = game.world.lock().unwrap();
	let mut players = game.players.lock().unwrap();

	let input_tasks: Vec<Task> = game.task_queue.iter().map(|x| x.clone()).collect();
	game.task_queue.clear();
	let mut output_tasks: Vec<Task> = Vec::new();

	for task_item in input_tasks {
		if task_item.run_in_ticks > 0 {
			output_tasks.push(Task { task: task_item.task, run_in_ticks: task_item.run_in_ticks - 1 });
			continue;
		}
		match task_item.task {
			TaskItem::PlayerUseNetherPortal(uuid, new_dimension_name) => {
				let player = players.iter_mut().find(|x| x.get_common_entity_data().uuid == uuid).unwrap();
				let dimension = world.dimensions.get(&new_dimension_name).unwrap();

				let current_position = player.get_position();
				let new_position = if new_dimension_name == "minecraft:overworld" {
					BlockPosition::from(EntityPosition {
						x: current_position.x * 8.0,
						y: current_position.y,
						z: current_position.z * 8.0,
						..current_position
					})
				} else if new_dimension_name == "minecraft:the_nether" {
					BlockPosition::from(EntityPosition {
						x: current_position.x / 8.0,
						y: current_position.y,
						z: current_position.z / 8.0,
						..current_position
					})
				} else {
					current_position.into()
				};

				let mut chunks_to_add: Vec<Chunk> = Vec::new();
				let mut entities_to_add: Vec<Entity> = Vec::new();
				for x in (new_position.x - lib::VIEW_DISTANCE as i32)..=(new_position.x + lib::VIEW_DISTANCE as i32) {
					for z in (new_position.z - lib::VIEW_DISTANCE as i32)..=(new_position.z + lib::VIEW_DISTANCE as i32) {
						if !dimension.chunks.contains_key(&(x, z)) {
							chunks_to_add.push(world.loader.load_chunk(x, z, &game.block_state_data, &new_dimension_name));
							entities_to_add.append(&mut world.loader.load_entities_in_chunk(x, z, &game.entity_id_manager, &new_dimension_name));
						}
					}
				}

				let dimension = world.dimensions.get_mut(&new_dimension_name).unwrap();
				for chunk in chunks_to_add {
					dimension.chunks.insert((chunk.x, chunk.z), chunk);
				}
				dimension.entities.append(&mut entities_to_add);

				let x_range: Vec<i32> = (0..32).zip((-32..0).rev()).flat_map(|(a, b)| [a, b]).collect();
				let z_range: Vec<i32> = (0..32).zip((-32..0).rev()).flat_map(|(a, b)| [a, b]).collect();

				let nether_portal_block_ids: Vec<u16> =
					data::blocks::get_block_from_name("minecraft:nether_portal", &game.block_state_data).states.iter().map(|x| x.id).collect();

				let mut portal_location: Option<BlockPosition> = None;
				for y in 0..256 {
					for x in &x_range {
						for z in &z_range {
							let position_to_check = BlockPosition { x: *x + new_position.x, y, z: *z + new_position.z };

							let block = dimension.get_block(position_to_check);

							if block.is_ok_and(|x| nether_portal_block_ids.contains(&x)) {
								portal_location = Some(position_to_check);
							}
						}
					}
				}

				if let Some(portal_location) = portal_location {
					player.change_dimension(
						&new_dimension_name,
						players_clone,
						dimension,
						&game.packet_sender,
						portal_location,
						&game.block_state_data,
					);
				} else {
					let obsidian_block_id =
						data::blocks::get_block_from_name("minecraft:obsidian", &game.block_state_data).states.first().unwrap().id;
					let nether_portal_block_id = *nether_portal_block_ids.first().unwrap();
					let blocks_to_create = [
						(BlockPosition { x: new_position.x, y: new_position.y, z: new_position.z }, nether_portal_block_id),
						(BlockPosition { x: new_position.x + 1, y: new_position.y, z: new_position.z }, nether_portal_block_id),
						(BlockPosition { x: new_position.x, y: new_position.y + 1, z: new_position.z }, nether_portal_block_id),
						(BlockPosition { x: new_position.x + 1, y: new_position.y + 1, z: new_position.z }, nether_portal_block_id),
						(BlockPosition { x: new_position.x, y: new_position.y + 2, z: new_position.z }, nether_portal_block_id),
						(BlockPosition { x: new_position.x + 1, y: new_position.y + 2, z: new_position.z }, nether_portal_block_id),
						(BlockPosition { x: new_position.x, y: new_position.y - 1, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x - 1, y: new_position.y - 1, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x + 1, y: new_position.y - 1, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x + 2, y: new_position.y - 1, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x, y: new_position.y - 1, z: new_position.z + 1 }, obsidian_block_id),
						(BlockPosition { x: new_position.x, y: new_position.y - 1, z: new_position.z - 1 }, obsidian_block_id),
						(BlockPosition { x: new_position.x + 1, y: new_position.y - 1, z: new_position.z - 1 }, obsidian_block_id),
						(BlockPosition { x: new_position.x + 1, y: new_position.y - 1, z: new_position.z + 1 }, obsidian_block_id),
						(BlockPosition { x: new_position.x - 1, y: new_position.y, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x + 2, y: new_position.y, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x - 1, y: new_position.y + 1, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x + 2, y: new_position.y + 1, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x - 1, y: new_position.y + 2, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x + 2, y: new_position.y + 2, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x - 1, y: new_position.y + 3, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x + 2, y: new_position.y + 3, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x, y: new_position.y + 3, z: new_position.z }, obsidian_block_id),
						(BlockPosition { x: new_position.x + 1, y: new_position.y + 3, z: new_position.z }, obsidian_block_id),
					];

					for block_to_create in blocks_to_create {
						dimension.overwrite_block(block_to_create.0, block_to_create.1).unwrap();
						game.packet_sender.send_packet_to_everyone_in_dimension(
							players_clone,
							&new_dimension_name,
							lib::packets::clientbound::play::BlockUpdate::PACKET_ID,
							lib::packets::clientbound::play::BlockUpdate { location: block_to_create.0, block_id: block_to_create.1 as i32 },
						);
					}

					player.change_dimension(&new_dimension_name, players_clone, dimension, &game.packet_sender, new_position, &game.block_state_data);
				}
			}
			TaskItem::PlayerUseEndPortal(uuid, new_dimension_name) => {
				let player = players.iter_mut().find(|x| x.get_common_entity_data().uuid == uuid).unwrap();
				let default_spawn_location = world.default_spawn_location;
				let ender_dragon_killed = world.ender_dragon_killed;
				let ender_dragon_uuid = world.ender_dragon_uuid;
				let dimension = world.dimensions.get(&new_dimension_name).unwrap();

				if new_dimension_name == "minecraft:the_end" {
					let new_position = BlockPosition { x: 100, y: 49, z: 0 };

					let mut chunks_to_add: Vec<Chunk> = Vec::new();
					let mut entities_to_add: Vec<Entity> = Vec::new();
					for x in (new_position.x - lib::VIEW_DISTANCE as i32)..=(new_position.x + lib::VIEW_DISTANCE as i32) {
						for z in (new_position.z - lib::VIEW_DISTANCE as i32)..=(new_position.z + lib::VIEW_DISTANCE as i32) {
							if !dimension.chunks.contains_key(&(x, z)) {
								chunks_to_add.push(world.loader.load_chunk(x, z, &game.block_state_data, &new_dimension_name));
								entities_to_add.append(&mut world.loader.load_entities_in_chunk(x, z, &game.entity_id_manager, &new_dimension_name));
							}
						}
					}

					let dimension = world.dimensions.get_mut(&new_dimension_name).unwrap();
					for chunk in chunks_to_add {
						dimension.chunks.insert((chunk.x, chunk.z), chunk);
					}
					dimension.entities.append(&mut entities_to_add);

					//Spawn end platform
					let obsidian_block_id =
						data::blocks::get_block_from_name("minecraft:obsidian", &game.block_state_data).states.first().unwrap().id;

					for x in 98..=102 {
						for z in -2..=2 {
							let position = BlockPosition { x, y: 48, z };
							dimension.overwrite_block(position, obsidian_block_id).unwrap();
							game.packet_sender.send_packet_to_everyone_in_dimension(
								players_clone,
								&new_dimension_name,
								lib::packets::clientbound::play::BlockUpdate::PACKET_ID,
								lib::packets::clientbound::play::BlockUpdate { location: position, block_id: obsidian_block_id as i32 },
							);
						}
					}
					for x in 98..=102 {
						for y in 49..=51 {
							for z in -2..=2 {
								let position = BlockPosition { x, y, z };
								dimension.overwrite_block(position, 0).unwrap();
								game.packet_sender.send_packet_to_everyone_in_dimension(
									players_clone,
									&new_dimension_name,
									lib::packets::clientbound::play::BlockUpdate::PACKET_ID,
									lib::packets::clientbound::play::BlockUpdate { location: position, block_id: 0 },
								);
							}
						}
					}

					//Spawn end portal
					let bedrock_block_id = data::blocks::get_block_from_name("minecraft:bedrock", &game.block_state_data).states.first().unwrap().id;
					let bedrock_block_positions = vec![
						BlockPosition { x: 1, y: 64, z: 2 },
						BlockPosition { x: 0, y: 64, z: 2 },
						BlockPosition { x: -1, y: 64, z: 2 },
						BlockPosition { x: 2, y: 64, z: 1 },
						BlockPosition { x: 1, y: 64, z: 1 },
						BlockPosition { x: 0, y: 64, z: 1 },
						BlockPosition { x: -1, y: 64, z: 1 },
						BlockPosition { x: -2, y: 64, z: 1 },
						BlockPosition { x: 2, y: 64, z: 0 },
						BlockPosition { x: 1, y: 64, z: 0 },
						BlockPosition { x: 0, y: 64, z: 0 },
						BlockPosition { x: -1, y: 64, z: 0 },
						BlockPosition { x: -2, y: 64, z: 0 },
						BlockPosition { x: 2, y: 64, z: -1 },
						BlockPosition { x: 1, y: 64, z: -1 },
						BlockPosition { x: 0, y: 64, z: -1 },
						BlockPosition { x: -1, y: 64, z: -1 },
						BlockPosition { x: -2, y: 64, z: -1 },
						BlockPosition { x: 1, y: 64, z: -2 },
						BlockPosition { x: 0, y: 64, z: -2 },
						BlockPosition { x: -1, y: 64, z: -2 },
						BlockPosition { x: 1, y: 65, z: 3 },
						BlockPosition { x: 0, y: 65, z: 3 },
						BlockPosition { x: -1, y: 65, z: 3 },
						BlockPosition { x: 2, y: 65, z: 2 },
						BlockPosition { x: -2, y: 65, z: 2 },
						BlockPosition { x: 3, y: 65, z: 1 },
						BlockPosition { x: -3, y: 65, z: 1 },
						BlockPosition { x: 3, y: 65, z: 0 },
						BlockPosition { x: -3, y: 65, z: 0 },
						BlockPosition { x: 3, y: 65, z: -1 },
						BlockPosition { x: -3, y: 65, z: -1 },
						BlockPosition { x: 2, y: 65, z: -2 },
						BlockPosition { x: -2, y: 65, z: -2 },
						BlockPosition { x: 1, y: 65, z: -3 },
						BlockPosition { x: 0, y: 65, z: -3 },
						BlockPosition { x: -1, y: 65, z: -3 },
						BlockPosition { x: 0, y: 65, z: 0 },
						BlockPosition { x: 0, y: 66, z: 0 },
						BlockPosition { x: 0, y: 67, z: 0 },
						BlockPosition { x: 0, y: 68, z: 0 },
					];

					for position in bedrock_block_positions {
						dimension.overwrite_block(position, bedrock_block_id).unwrap();
						game.packet_sender.send_packet_to_everyone_in_dimension(
							players_clone,
							&new_dimension_name,
							lib::packets::clientbound::play::BlockUpdate::PACKET_ID,
							lib::packets::clientbound::play::BlockUpdate { location: position, block_id: bedrock_block_id as i32 },
						);
					}

					//Spawn ender dragon, if needed
					if !ender_dragon_killed && ender_dragon_uuid.is_none() {
						let new_entity = entity::new(
							"minecraft:ender_dragon",
							CommonEntity {
								position: EntityPosition { x: 0.0, y: 69.0, z: 0.0, ..Default::default() },
								velocity: EntityPosition::default(),
								uuid: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros(), //TODO: add proper UUID
								entity_id: game.entity_id_manager.get_new(),
								..Default::default()
							},
							NbtListTag::TagCompound(Vec::new()),
						)
						.unwrap();

						game.entity_id_manager.advance_by(8);
						game.packet_sender.send_packet_to_everyone(
							players_clone,
							lib::packets::clientbound::play::BossBar::PACKET_ID,
							lib::packets::clientbound::play::BossBar {
								uuid: 0,
								action: lib::packets::clientbound::play::BossBarAction::Add {
									title: NbtTag::Root(vec![
										NbtTag::String("type".to_string(), "text".to_string()),
										NbtTag::String("text".to_string(), "AAAAAAH The Ender DRAGON!!!".to_string()),
									]),
									health: 1.0,
									color: 5,
									division: 1,
									flags: 0b0000_0111,
								},
							},
						);

						let packet = new_entity.to_spawn_entity_packet();
						let ender_dragon_uuid = new_entity.get_common_entity_data().uuid;
						dimension.add_entity(new_entity);

						game.packet_sender.send_packet_to_everyone_in_dimension(
							players_clone,
							"minecraft:the_end",
							lib::packets::clientbound::play::SpawnEntity::PACKET_ID,
							packet,
						);

						world.ender_dragon_uuid = Some(ender_dragon_uuid);
					}
					let dimension = world.dimensions.get_mut(&new_dimension_name).unwrap();
					player.change_dimension(&new_dimension_name, players_clone, dimension, &game.packet_sender, new_position, &game.block_state_data);
				} else {
					let dimension = world.dimensions.get_mut(&new_dimension_name).unwrap();
					player.change_dimension(
						&new_dimension_name,
						players_clone,
						dimension,
						&game.packet_sender,
						default_spawn_location,
						&game.block_state_data,
					);
					game.packet_sender.send_packet_to_player(
						&player.peer_socket_address,
						lib::packets::clientbound::play::GameEvent::PACKET_ID,
						lib::packets::clientbound::play::GameEvent { event: 4, value: 1.0 },
					);
				};
			}
			TaskItem::SendMessageToPlayer(uuid, message) => {
				let player = players.iter_mut().find(|x| x.get_common_entity_data().uuid == uuid).unwrap();
				game.packet_sender.send_packet_to_player(
					&player.peer_socket_address,
					lib::packets::clientbound::play::SystemChatMessage::PACKET_ID,
					lib::packets::clientbound::play::SystemChatMessage {
						content: NbtTag::Root(vec![
							NbtTag::String("type".to_string(), "text".to_string()),
							NbtTag::String("text".to_string(), message),
						]),
						overlay: true,
					},
				);
			}
			TaskItem::SendDebugSubscriptionData(uuid) => {
				let player = players.iter().find(|x| x.get_common_entity_data().uuid == uuid).unwrap();
				for packet in lib::debug_subscription::get_packets_for_player(world.dimensions.get(player.get_dimension()).unwrap()) {
					game.packet_sender.send_packet_to_player(
						&player.peer_socket_address,
						lib::packets::clientbound::play::DebugEntityValue::PACKET_ID,
						packet,
					);
				}
			}
			TaskItem::SendUpdateTimePacket => {
				game.packet_sender.send_packet_to_everyone(
					&players,
					lib::packets::clientbound::play::UpdateTime::PACKET_ID,
					lib::packets::clientbound::play::UpdateTime { world_age: world.world_age, time_of_day: world.time, time_of_day_increasing: true },
				);
			}
			TaskItem::EnderDragonKilled => {
				world.ender_dragon_killed = true;
				world.ender_dragon_uuid = None;

				let dimension = world.dimensions.get_mut("minecraft:the_end").unwrap();

				let endportal_block_id =
					data::blocks::get_block_from_name("minecraft:end_portal", &game.block_state_data).states.first().unwrap().id;
				let endportal_block_positions = vec![
					BlockPosition { x: 1, y: 65, z: 2 },
					BlockPosition { x: 0, y: 65, z: 2 },
					BlockPosition { x: -1, y: 65, z: 2 },
					BlockPosition { x: 2, y: 65, z: 1 },
					BlockPosition { x: 1, y: 65, z: 1 },
					BlockPosition { x: 0, y: 65, z: 1 },
					BlockPosition { x: -1, y: 65, z: 1 },
					BlockPosition { x: -2, y: 65, z: 1 },
					BlockPosition { x: 2, y: 65, z: 0 },
					BlockPosition { x: 1, y: 65, z: 0 },
					BlockPosition { x: -1, y: 65, z: 0 },
					BlockPosition { x: -2, y: 65, z: 0 },
					BlockPosition { x: 2, y: 65, z: -1 },
					BlockPosition { x: 1, y: 65, z: -1 },
					BlockPosition { x: 0, y: 65, z: -1 },
					BlockPosition { x: -1, y: 65, z: -1 },
					BlockPosition { x: -2, y: 65, z: -1 },
					BlockPosition { x: 1, y: 65, z: -2 },
					BlockPosition { x: 0, y: 65, z: -2 },
					BlockPosition { x: -1, y: 65, z: -2 },
				];

				for position in endportal_block_positions {
					dimension.overwrite_block(position, endportal_block_id).unwrap();
					game.packet_sender.send_packet_to_everyone_in_dimension(
						players_clone,
						"minecraft:the_end",
						lib::packets::clientbound::play::BlockUpdate::PACKET_ID,
						lib::packets::clientbound::play::BlockUpdate { location: position, block_id: endportal_block_id as i32 },
					);
				}

				let dragon_egg_block_id =
					data::blocks::get_block_from_name("minecraft:dragon_egg", &game.block_state_data).states.first().unwrap().id;
				dimension.overwrite_block(BlockPosition { x: 0, y: 69, z: 0 }, dragon_egg_block_id).unwrap();
				game.packet_sender.send_packet_to_everyone_in_dimension(
					players_clone,
					"minecraft:the_end",
					lib::packets::clientbound::play::BlockUpdate::PACKET_ID,
					lib::packets::clientbound::play::BlockUpdate {
						location: BlockPosition { x: 0, y: 69, z: 0 },
						block_id: dragon_egg_block_id as i32,
					},
				);
			}
		}
	}

	for task in output_tasks {
		game.task_queue.insert(task.clone());
	}
}
