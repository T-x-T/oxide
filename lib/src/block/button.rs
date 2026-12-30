use super::*;

pub fn get_block_state_id(
	cardinal_direction: CardinalDirection,
	face: u8,
	position: BlockPosition,
	used_item_name: &str,
	block_states: &HashMap<String, Block>,
) -> Vec<(u16, BlockPosition)> {
	let block = data::blocks::get_block_from_name(used_item_name, block_states);
	let mut output: Vec<(u16, BlockPosition)> = Vec::new();

	let button_face = match face {
		1 => ButtonFace::Floor,
		2..=5 => ButtonFace::Wall,
		_ => ButtonFace::Ceiling,
	};

	let button_facing = if button_face == ButtonFace::Wall {
		match cardinal_direction {
			CardinalDirection::North => ButtonFacing::South,
			CardinalDirection::East => ButtonFacing::West,
			CardinalDirection::South => ButtonFacing::North,
			CardinalDirection::West => ButtonFacing::East,
		}
	} else {
		match cardinal_direction {
			CardinalDirection::North => ButtonFacing::North,
			CardinalDirection::East => ButtonFacing::East,
			CardinalDirection::South => ButtonFacing::South,
			CardinalDirection::West => ButtonFacing::West,
		}
	};

	output.push((
		block
			.states
			.iter()
			.find(|x| {
				x.properties.contains(&Property::ButtonFace(button_face.clone()))
					&& x.properties.contains(&Property::ButtonFacing(button_facing.clone()))
					&& x.properties.contains(&Property::ButtonPowered(ButtonPowered::False))
			})
			.unwrap()
			.id,
		position,
	));

	return output;
}

pub fn update(position: BlockPosition, dimension: &Dimension, _block_states: &HashMap<String, Block>, block_id: u16) -> BlockUpdateOutcome {
	let state = data::blocks::get_block_state_from_block_state_id(block_id);
	let position_to_check = if state.properties.contains(&Property::ButtonFace(ButtonFace::Wall)) {
		if state.properties.contains(&Property::ButtonFacing(ButtonFacing::North)) {
			BlockPosition { z: position.z + 1, ..position }
		} else if state.properties.contains(&Property::ButtonFacing(ButtonFacing::South)) {
			BlockPosition { z: position.z - 1, ..position }
		} else if state.properties.contains(&Property::ButtonFacing(ButtonFacing::East)) {
			BlockPosition { x: position.x - 1, ..position }
		} else {
			BlockPosition { x: position.x + 1, ..position }
		}
	} else if state.properties.contains(&Property::ButtonFace(ButtonFace::Ceiling)) {
		BlockPosition { x: position.z + 1, ..position }
	} else {
		BlockPosition { x: position.z - 1, ..position }
	};

	let block_placed_against = dimension.get_block(position_to_check).unwrap_or_default();
	let block_type_placed_against = data::blocks::get_type_from_block_state_id(block_placed_against);
	if block_type_placed_against.has_no_collision_box() {
		return BlockUpdateOutcome::DestroyAndDropSelf(block_id);
	}
	return BlockUpdateOutcome::DoNothing;
}
