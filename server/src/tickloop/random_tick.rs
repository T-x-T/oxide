use rand::Rng;

use super::*;

pub fn process(game: Arc<Game>, players_clone: &[Player]) {
	let mut world = game.world.lock().unwrap();
	let mut players = game.players.lock().unwrap();

	for dimension in world.dimensions.values_mut() {
		let mut blocks_to_update: Vec<(BlockPosition, u16)> = Vec::new();
		for chunk in dimension.chunks.values() {
			if chunk.keep_loaded_for_ticks <= 0 {
				continue;
			}
			let mut rng = rand::rng();
			for _ in 0..lib::RANDOM_TICK_SPEED {
				let chunk_section_index = rng.random_range(0..if dimension.lowest_block_y == 0 { 16 } else { 24 });
				if chunk.sections[chunk_section_index].blocks.is_empty() {
					break;
				}
				let block_index_to_tick = rng.random_range(0..(16 * 16 * 16));
				let block_id_to_tick = chunk.sections[chunk_section_index].blocks[block_index_to_tick as usize];

				let x: i32 = (block_index_to_tick & 0b0000_0000_1111) + (chunk.x * 16);
				let y: i16 = (((block_index_to_tick & 0b1111_0000_0000) >> 8) as i16) + ((chunk_section_index as i16 - 4) * 16);
				let z: i32 = ((block_index_to_tick & 0b0000_1111_0000) >> 4) + (chunk.z * 16);

				let position = BlockPosition { x, y, z };

				let mut new_blocks = lib::block::tick(block_id_to_tick, dimension, position, &game.block_state_data);

				if !new_blocks.is_empty() && block_id_to_tick != new_blocks.first().unwrap().1 {
					blocks_to_update.append(&mut new_blocks);
				}
			}
		}

		for (position, new_block_id) in blocks_to_update {
			let res = dimension.overwrite_block(position, new_block_id).unwrap();

			#[allow(clippy::collapsible_if)]
			if let Some(res) = res {
				if matches!(res, BlockOverwriteOutcome::DestroyBlockentity) {
					let block_entity =
						dimension.get_chunk_from_position(position).unwrap().block_entities.iter().find(|x| x.get_position() == position).unwrap();
					let block_entity = block_entity.clone(); //So we get rid of the immutable borrow, so we can borrow world mutably again
					block_entity.remove_self(&mut players, dimension, &game.packet_sender, &game.entity_id_manager);
				}
			};

			game.packet_sender.send_packet_to_everyone_in_dimension(
				players_clone,
				&dimension.name,
				lib::packets::clientbound::play::BlockUpdate::PACKET_ID,
				lib::packets::clientbound::play::BlockUpdate { location: position, block_id: new_block_id as i32 },
			);
		}
	}
}
