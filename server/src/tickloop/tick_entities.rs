use super::*;

pub fn process(game: Arc<Game>, players_clone: &[Player]) {
	let mut world = game.world.lock().unwrap();
	for dimension in &mut world.dimensions {
		let mut entities = std::mem::take(&mut dimension.1.entities);
		let mut entity_ids: Vec<i32> = entities.iter().map(|x| x.get_common_entity_data().entity_id).collect();
		entity_ids.sort();
		let entity_id_count = entity_ids.len();
		entity_ids.dedup();
		if entity_id_count != entity_ids.len() {
			println!("duplicate entity ids: {}", entity_id_count - entity_ids.len());
		}
		//Kinda dangerous, because we will silently overwrite dimension.entities at the end of the tick
		dimension.1.entities = entities.clone();
		let mut entity_tick_outcomes: Vec<(i32, EntityTickOutcome)> = Vec::new();
		for entity in &mut entities {
			let chunk_coordinates = BlockPosition::from(entity.get_common_entity_data().position).convert_to_coordinates_of_chunk();
			if let Some(chunk) = dimension.1.chunks.get(&(chunk_coordinates.x, chunk_coordinates.z)) {
				if chunk.keep_loaded_for_ticks <= 0 {
					continue;
				}
			} else {
				continue;
			}

			let outcomes = entity.tick(dimension.1, players_clone, &game.packet_sender, &game.entity_id_manager, &game.block_state_data);
			for outcome in outcomes {
				entity_tick_outcomes.push((entity.get_common_entity_data().entity_id, outcome));
			}
		}
		dimension.1.entities = entities;
		super::process_entity_tick_outcome::process(entity_tick_outcomes, game.clone(), players_clone, dimension.1);
	}
}
