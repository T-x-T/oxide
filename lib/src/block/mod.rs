use crate::packets::Packet;
use crate::types::*;
use basic_types::blocks::*;
use data::inventory::Inventory;
use std::collections::HashMap;
use std::error::Error;

mod barell;
mod bed;
mod beetroot;
#[allow(clippy::module_inception)]
mod block;
mod button;
mod carrot;
mod chest;
mod crop;
mod door;
mod end_portal_frame;
mod ender_chest;
mod farm;
mod fence;
mod fencegate;
mod fire;
mod iron_bars;
mod ladder;
mod nether_portal;
mod potato;
mod rotated_pillar;
mod sapling;
mod slab;
mod stained_glass_pane;
mod stair;
mod trapdoor;
mod trapped_chest;

pub fn get_block_state_id(
	face: u8,
	cardinal_direction: CardinalDirection,
	pitch: f32,
	dimension: &Dimension,
	position: BlockPosition,
	used_item_name: &str,
	cursor_position_x: f32,
	cursor_position_y: f32,
	cursor_position_z: f32,
	block_states: &HashMap<String, Block>,
	players: &[Player],
) -> Vec<(u16, BlockPosition)> {
	let block = data::blocks::get_block_from_name(used_item_name, block_states);
	if block.block_name == "minecraft:air" {
		return Vec::new();
	}

	let block_id_at_position = dimension.get_block(position).unwrap_or_default();
	let block_at_location = data::blocks::get_block_name_from_block_state_id(block_id_at_position);
	let block_tags = data::tags::get_block();
	let replaceable_blocks = block_tags.get("replaceable").unwrap();
	if !replaceable_blocks.contains(&block_at_location) {
		return Vec::new();
	}

	let mut output: Vec<(u16, BlockPosition)> = Vec::new();

	match block.block_type {
		Type::RotatedPillar => output.append(&mut rotated_pillar::get_block_state_id(
			face,
			cardinal_direction,
			dimension,
			position,
			used_item_name,
			cursor_position_x,
			cursor_position_y,
			cursor_position_z,
			block_states,
		)),
		Type::Barrel => output.append(&mut barell::get_block_state_id(
			face,
			cardinal_direction,
			pitch,
			dimension,
			position,
			used_item_name,
			cursor_position_x,
			cursor_position_y,
			cursor_position_z,
			block_states,
		)),
		Type::Chest => output.append(&mut chest::get_block_state_id(cardinal_direction, position, used_item_name, block_states)),
		Type::TrappedChest => output.append(&mut trapped_chest::get_block_state_id(cardinal_direction, position, used_item_name, block_states)),
		Type::EnderChest => output.append(&mut ender_chest::get_block_state_id(cardinal_direction, position, used_item_name, block_states)),
		Type::Door => output.append(&mut door::get_block_state_id(
			face,
			cardinal_direction,
			dimension,
			position,
			used_item_name,
			cursor_position_x,
			cursor_position_y,
			cursor_position_z,
			block_states,
		)),
		Type::Trapdoor => output.append(&mut trapdoor::get_block_state_id(
			face,
			cardinal_direction,
			dimension,
			position,
			used_item_name,
			cursor_position_x,
			cursor_position_y,
			cursor_position_z,
			block_states,
		)),
		Type::FenceGate => output.append(&mut fencegate::get_block_state_id(
			face,
			cardinal_direction,
			dimension,
			position,
			used_item_name,
			cursor_position_x,
			cursor_position_y,
			cursor_position_z,
			block_states,
		)),
		Type::Slab => output.append(&mut slab::get_block_state_id(face, cursor_position_y, dimension, position, used_item_name, block_states)),
		Type::Stair => output.append(&mut stair::get_block_state_id(
			face,
			cardinal_direction,
			cursor_position_y,
			dimension,
			position,
			used_item_name,
			block_states,
		)),
		Type::IronBars => output.append(&mut iron_bars::get_block_state_id(dimension, position, used_item_name, block_states)),
		Type::StainedGlassPane => output.append(&mut stained_glass_pane::get_block_state_id(dimension, position, used_item_name, block_states)),
		Type::Fence => output.append(&mut fence::get_block_state_id(dimension, position, used_item_name, block_states)),
		Type::Fire => output.append(&mut fire::get_block_state_id(dimension, position, used_item_name, face, block_states)),
		Type::EndPortalFrame => output.append(&mut end_portal_frame::get_block_state_id(
			face,
			cardinal_direction,
			dimension,
			position,
			used_item_name,
			cursor_position_x,
			cursor_position_y,
			cursor_position_z,
			block_states,
		)),
		Type::Bed => output.append(&mut bed::get_block_state_id(cardinal_direction, dimension, position, used_item_name, block_states)),
		Type::Ladder => output.append(&mut ladder::get_block_state_id(
			face,
			cardinal_direction,
			dimension,
			position,
			used_item_name,
			cursor_position_x,
			cursor_position_y,
			cursor_position_z,
			block_states,
		)),
		Type::Button => output.append(&mut button::get_block_state_id(cardinal_direction, face, position, used_item_name, block_states)),
		_ => (),
	}

	if output.is_empty() {
		output.push((block.states[block.default_state].id, position));
	}

	for (block_state_id, position_to_check) in &output {
		let blocks_collision_shape = get_collision_shape(*block_state_id, *position_to_check, block_states);
		let closeby_players: Vec<&Player> =
			players.iter().filter(|x| x.get_common_entity_data().position.distance_to((*position_to_check).into()) < 2.0).collect();
		for player in closeby_players {
			let mut collision_shape = player.get_common_entity_data().collision_shape.clone();
			collision_shape.set_base_coordinates(EntityPosition {
				y: player.get_common_entity_data().position.y + 0.1,
				..player.get_common_entity_data().position
			});
			if collision_shape.collides_with(&blocks_collision_shape) {
				return vec![(0, position)];
			}
		}

		let closeby_entities: Vec<&Entity> = dimension
			.entities
			.iter()
			.filter(|x| x.get_type_string() != "minecraft:item")
			.filter(|x| x.get_common_entity_data().position.distance_to((*position_to_check).into()) < 10.0)
			.collect();
		for entity in closeby_entities {
			let mut collision_shape = entity.get_common_entity_data().collision_shape.clone();
			collision_shape.set_base_coordinates(entity.get_common_entity_data().position);
			if collision_shape.collides_with(&blocks_collision_shape) {
				return vec![(0, position)];
			}
		}
	}

	return output;
}

#[derive(Debug, Clone, Copy)]
pub enum BlockUpdateOutcome {
	DoNothing,
	ChangeOwnBlockId(u16),
	DestroyAndDropSelf(u16),
}

impl BlockUpdateOutcome {
	pub fn handle(
		self,
		dimension: &mut Dimension,
		position: BlockPosition,
		players: &mut [Player],
		packet_sender: &PacketSender,
		entity_id_manager: &EntityIdManager,
		block_state_data: &HashMap<String, basic_types::blocks::Block>,
		loot_tables: &HashMap<&'static str, HashMap<&'static str, loot_table::LootTable>>,
	) {
		match self {
			BlockUpdateOutcome::DoNothing => return,
			BlockUpdateOutcome::ChangeOwnBlockId(new_block_id) => {
				let res = dimension.overwrite_block(position, new_block_id).unwrap();

				if res.is_some() && matches!(res.unwrap(), BlockOverwriteOutcome::DestroyBlockentity) {
					let block_entity =
						dimension.get_chunk_from_position(position).unwrap().block_entities.iter().find(|x| x.get_position() == position).unwrap();
					let block_entity = block_entity.clone(); //So we get rid of the immutable borrow, so we can borrow world mutably again
					block_entity.remove_self(players, dimension, packet_sender, entity_id_manager);
				}

				packet_sender.send_packet_to_everyone_in_dimension(
					players,
					&dimension.name,
					crate::packets::clientbound::play::BlockUpdate::PACKET_ID,
					crate::packets::clientbound::play::BlockUpdate { location: position, block_id: new_block_id as i32 },
				);
			}
			BlockUpdateOutcome::DestroyAndDropSelf(old_block_id) => {
				packet_sender.send_packet_to_everyone_in_dimension(
					players,
					&dimension.name,
					crate::packets::clientbound::play::BlockUpdate::PACKET_ID,
					crate::packets::clientbound::play::BlockUpdate { location: position, block_id: 0 },
				);

				let res = dimension.overwrite_block(position, 0).unwrap();

				if res.is_some() && matches!(res.unwrap(), BlockOverwriteOutcome::DestroyBlockentity) {
					let block_entity =
						dimension.get_chunk_from_position(position).unwrap().block_entities.iter().find(|x| x.get_position() == position).unwrap();
					let block_entity = block_entity.clone(); //So we get rid of the immutable borrow, so we can borrow world mutably again
					block_entity.remove_self(players, dimension, packet_sender, entity_id_manager);
				}

				let items_to_drop = crate::loot_table::get_block_drops(loot_tables, old_block_id, &Slot::default(), block_state_data, None);

				for item_to_drop in items_to_drop {
					if !item_to_drop.is_empty() {
						dimension.summon_item(position.into(), item_to_drop, None, players, packet_sender, entity_id_manager, 0);
					}
				}
			}
		}
	}
}

pub fn update_all_recursively(
	dimension: &mut Dimension,
	position: BlockPosition,
	players: &mut [Player],
	packet_sender: &PacketSender,
	entity_id_manager: &EntityIdManager,
	block_state_data: &HashMap<String, basic_types::blocks::Block>,
	loot_tables: &HashMap<&'static str, HashMap<&'static str, loot_table::LootTable>>,
) {
	let blocks_to_update = [
		BlockPosition { x: position.x + 1, ..position },
		BlockPosition { x: position.x - 1, ..position },
		BlockPosition { y: position.y + 1, ..position },
		BlockPosition { y: position.y - 1, ..position },
		BlockPosition { z: position.z + 1, ..position },
		BlockPosition { z: position.z - 1, ..position },
	];

	for block_to_update in blocks_to_update {
		let Ok(res) = crate::block::update(block_to_update, dimension, block_state_data) else {
			continue;
		};
		res.handle(dimension, block_to_update, players, packet_sender, entity_id_manager, block_state_data, loot_tables);
		if !matches!(res, BlockUpdateOutcome::DoNothing) {
			update_all_recursively(dimension, block_to_update, players, packet_sender, entity_id_manager, block_state_data, loot_tables);
		}
	}
}

fn update(
	position: BlockPosition,
	dimension: &Dimension,
	block_states: &HashMap<String, Block>,
) -> Result<BlockUpdateOutcome, Box<dyn Error>> {
	let block_state_id = dimension.get_block(position)?;
	let block_type = data::blocks::get_type_from_block_state_id(block_state_id);

	let res = match block_type {
		Type::Stair => stair::update(position, dimension, block_states, block_state_id),
		Type::IronBars => iron_bars::update(position, dimension, block_states, block_state_id),
		Type::StainedGlassPane => stained_glass_pane::update(position, dimension, block_states, block_state_id),
		Type::Fence => fence::update(position, dimension, block_states, block_state_id),
		Type::Door => door::update(position, dimension, block_states, block_state_id),
		Type::Crop => crop::update(position, dimension, block_states, block_state_id),
		Type::Beetroot => beetroot::update(position, dimension, block_states, block_state_id),
		Type::Carrot => carrot::update(position, dimension, block_states, block_state_id),
		Type::Potato => potato::update(position, dimension, block_states, block_state_id),
		Type::NetherPortal => nether_portal::update(position, dimension, block_states, block_state_id),
		Type::Bed => bed::update(position, dimension, block_states, block_state_id),
		Type::Ladder => ladder::update(position, dimension, block_states, block_state_id),
		Type::Button => button::update(position, dimension, block_states, block_state_id),
		_ => BlockUpdateOutcome::DoNothing,
	};

	return Ok(res);
}


#[derive(Debug, PartialEq)]
pub enum BlockInteractionResult {
	OverwriteBlocks(Vec<(u16, BlockPosition)>),
	OpenInventory(Inventory),
	OpenSignEditor,
	GoToBed(BlockPosition),
	Nothing,
}

impl BlockInteractionResult {
	pub fn handle(
		self,
		dimension: &Dimension,
		position: BlockPosition,
		player: &mut Player,
		players: &[Player],
		block_id_at_location: u16,
		packet_sender: &PacketSender,
	) -> Result<Vec<(u16, BlockPosition)>, Box<dyn Error>> {
		match self {
			BlockInteractionResult::OverwriteBlocks(blocks) => Ok(blocks),
			BlockInteractionResult::OpenInventory(window_type) => {
				player.open_inventory(window_type, position, packet_sender, dimension);

				packet_sender.send_packet_to_everyone_in_dimension(
					players,
					&dimension.name,
					crate::packets::clientbound::play::BlockAction::PACKET_ID,
					crate::packets::clientbound::play::BlockAction {
						location: position,
						action_id: 1,
						action_parameter: 1,
						block_type: block_id_at_location as i32,
					},
				);
				Ok(Vec::new())
			}
			BlockInteractionResult::OpenSignEditor => {
				packet_sender.send_packet_to_player(
					&player.peer_socket_address,
					crate::packets::clientbound::play::OpenSignEditor::PACKET_ID,
					crate::packets::clientbound::play::OpenSignEditor { location: position, is_front_text: true },
				);
				Ok(Vec::new())
			}
			BlockInteractionResult::GoToBed(position_of_bed) => {
				player.set_is_sleeping(players, packet_sender, true, Some(position_of_bed), dimension)?;
				Ok(Vec::new())
			}
			BlockInteractionResult::Nothing => Ok(Vec::new()),
		}
	}
}

pub fn interact_with_block_at(
	location: BlockPosition,
	block_id_at_location: u16,
	face: u8,
	block_states: &HashMap<String, Block>,
	player: &mut Player,
	players_clone: &[Player],
	packet_sender: &PacketSender,
	dimension: &Dimension,
) -> BlockInteractionResult {
	let block_name_at_location = data::blocks::get_block_name_from_block_state_id(block_id_at_location);
	if ("minecraft:grass_block" == block_name_at_location || "minecraft:dirt" == block_name_at_location)
		&& data::tags::get_item().get("hoes").unwrap().contains(&player.get_held_item(true).clone().get_item_name())
	{
		let block = data::blocks::get_block_from_name("minecraft:farmland", block_states);
		let block_state_id = block.states.iter().find(|x| x.properties.contains(&Property::FarmMoisture(FarmMoisture::Num0))).unwrap().id;
		return BlockInteractionResult::OverwriteBlocks(vec![(block_state_id, location)]);
	}

	let block_type_at_location = data::blocks::get_type_from_block_state_id(block_id_at_location);

	return match block_type_at_location {
		Type::Bed => BlockInteractionResult::GoToBed(location),
		Type::Door => door::interact(location, block_id_at_location, face, block_states),
		Type::Trapdoor => trapdoor::interact(location, block_id_at_location, face, block_states),
		Type::FenceGate => fencegate::interact(location, block_id_at_location, face, block_states),
		Type::EndPortalFrame => {
			end_portal_frame::interact(location, block_id_at_location, face, player, players_clone, packet_sender, block_states, dimension)
		}
		Type::CraftingTable => BlockInteractionResult::OpenInventory(Inventory::Crafting),
		Type::Chest => BlockInteractionResult::OpenInventory(Inventory::Generic9x3),
		Type::TrappedChest => BlockInteractionResult::OpenInventory(Inventory::Generic9x3),
		Type::EnderChest => BlockInteractionResult::OpenInventory(Inventory::Generic9x3),
		Type::Barrel => BlockInteractionResult::OpenInventory(Inventory::Generic9x3),
		Type::Dispenser => BlockInteractionResult::OpenInventory(Inventory::Generic3x3),
		Type::Dropper => BlockInteractionResult::OpenInventory(Inventory::Generic3x3),
		Type::Crafter => BlockInteractionResult::OpenInventory(Inventory::Crafter3x3),
		Type::Anvil => BlockInteractionResult::OpenInventory(Inventory::Anvil),
		Type::Beacon => BlockInteractionResult::OpenInventory(Inventory::Beacon),
		Type::BlastFurnace => BlockInteractionResult::OpenInventory(Inventory::BlastFurnace),
		Type::BrewingStand => BlockInteractionResult::OpenInventory(Inventory::BrewingStand),
		Type::EnchantmentTable => BlockInteractionResult::OpenInventory(Inventory::Enchantment),
		Type::Furnace => BlockInteractionResult::OpenInventory(Inventory::Furnace),
		Type::Grindstone => BlockInteractionResult::OpenInventory(Inventory::Grindstone),
		Type::Hopper => BlockInteractionResult::OpenInventory(Inventory::Hopper),
		Type::Lectern => BlockInteractionResult::OpenInventory(Inventory::Lectern),
		Type::Loom => BlockInteractionResult::OpenInventory(Inventory::Loom),
		Type::ShulkerBox => BlockInteractionResult::OpenInventory(Inventory::ShulkerBox),
		Type::SmithingTable => BlockInteractionResult::OpenInventory(Inventory::Smithing),
		Type::Smoker => BlockInteractionResult::OpenInventory(Inventory::Smoker),
		Type::CartographyTable => BlockInteractionResult::OpenInventory(Inventory::CartographyTable),
		Type::Stonecutter => BlockInteractionResult::OpenInventory(Inventory::Stonecutter),
		Type::WallSign | Type::StandingSign | Type::WallHangingSign | Type::CeilingHangingSign => BlockInteractionResult::OpenSignEditor,
		_ => BlockInteractionResult::Nothing,
	};
}

pub fn get_hardness(block_id: u16, block_states: &HashMap<String, Block>) -> f32 {
	let block = data::blocks::get_block_from_block_state_id(block_id, block_states);

	return match block.block_type {
		Type::Barrel => 2.5,
		Type::Chest => 2.5,
		Type::Door => {
			if block.block_name == "minecraft:iron_door" {
				5.0
			} else {
				3.0
			}
		}
		Type::DropExperience => {
			if block.block_name.starts_with("deepslate") {
				4.5
			} else {
				3.0
			}
		}
		Type::EnderChest => 22.5,
		Type::Fence => 2.0,
		Type::FenceGate => 2.0,
		Type::IronBars => 5.0,
		Type::RotatedPillar => rotated_pillar::get_hardness(block_id, block, block_states),
		Type::Slab => slab::get_hardness(block_id, block, block_states),
		Type::StainedGlassPane => 0.3,
		Type::Stair => stair::get_hardness(block_id, block, block_states),
		Type::TallGrass => 0.0,
		Type::Trapdoor => trapdoor::get_hardness(block_id, block, block_states),
		Type::TrappedChest => 2.5,
		Type::Block => block::get_hardness(block_id, block, block_states),
		Type::TallDryGrass => 0.0,
		Type::DoublePlant => 0.0,
		Type::Crop => 0.0,
		Type::Carrot => 0.0,
		Type::Potato => 0.0,
		Type::Beetroot => 0.0,
		Type::Sapling => 0.0,
		Type::Torch => 0.0,
		Type::WallTorch => 0.0,
		Type::RedstoneTorch => 0.0,
		Type::RedstoneWallTorch => 0.0,
		Type::Flower => 0.0,
		Type::FlowerPot => 0.0,
		Type::TallFlower => 0.0,
		Type::Mushroom => 0.0,
		Type::LeafLitter => 0.0,
		Type::Azalea => 0.0,
		_ => 1.0,
	};
}

pub fn tick(
	current_block_state_id: u16,
	dimension: &Dimension,
	block_position: BlockPosition,
	block_states: &HashMap<String, Block>,
) -> Vec<(BlockPosition, u16)> {
	let block_type = data::blocks::get_type_from_block_state_id(current_block_state_id);

	let new_blocks = match block_type {
		Type::Crop => crop::tick(current_block_state_id, dimension, block_position, block_states),
		Type::Carrot => carrot::tick(current_block_state_id, dimension, block_position, block_states),
		Type::Potato => potato::tick(current_block_state_id, dimension, block_position, block_states),
		Type::Beetroot => beetroot::tick(current_block_state_id, dimension, block_position, block_states),
		Type::Farm => farm::tick(current_block_state_id, dimension, block_position, block_states),
		Type::Sapling => sapling::tick(current_block_state_id, dimension, block_position, block_states),
		_ => vec![(BlockPosition::default(), current_block_state_id)],
	};

	return new_blocks
		.into_iter()
		.map(|mut x| {
			x.0 = x.0 + block_position;
			x
		})
		.collect();
}

pub fn get_collision_shape(block_state_id: u16, position: BlockPosition, block_states: &HashMap<String, Block>) -> CollisionShape {
	let block_type_at_location = data::blocks::get_type_from_block_state_id(block_state_id);
	if block_type_at_location.has_no_collision_box() {
		return CollisionShape::default();
	}

	return match block_type_at_location {
		Type::Slab => slab::get_collision_shape(block_state_id, position, block_states),
		_ => CollisionShape::new_from_cuboid(Cuboid { x1: 0.0, y1: 0.0, z1: 0.0, x2: 1.0, y2: 1.0, z2: 1.0 }, position.into()),
	};
}

pub fn get_light_level(block_state_id: u16) -> u8 {
	let block_type_at_location = data::blocks::get_type_from_block_state_id(block_state_id);
	match block_type_at_location {
		Type::Block => {
			let block_name = data::blocks::get_block_name_from_block_state_id(block_state_id);
			match block_name {
				"minecraft:glowstone" => 15,
				"minecraft:sea_lantern" => 15,
				"minecraft:shroomlight" => 15,
				_ => 0,
			}
		}
		Type::Liquid => {
			let block_name = data::blocks::get_block_name_from_block_state_id(block_state_id);
			match block_name {
				"minecraft:lava" => 15,
				_ => 0,
			}
		}
		Type::Beacon => 15,
		Type::Conduit => 15,
		Type::Lantern => 15,
		Type::EndGateway => 15,
		Type::EndPortal => 15,
		Type::Fire => 15,
		Type::SeaPickle => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::SeaPicklePickles(SeaPicklePickles::Num4))
				&& block.properties.contains(&Property::SeaPickleWaterlogged(SeaPickleWaterlogged::True))
			{
				return 15;
			} else if block.properties.contains(&Property::SeaPicklePickles(SeaPicklePickles::Num3))
				&& block.properties.contains(&Property::SeaPickleWaterlogged(SeaPickleWaterlogged::True))
			{
				return 12;
			} else {
				return 0;
			}
		}
		Type::JackOLantern => 15,
		Type::LavaCauldron => 15,
		Type::Campfire => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::CampfireLit(CampfireLit::True)) {
				return 15;
			} else {
				return 0;
			}
		}
		Type::RedstoneLamp => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::RedstoneLampLit(RedstoneLampLit::True)) {
				return 15;
			} else {
				return 0;
			}
		}
		Type::RespawnAnchor => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::RespawnAnchorCharges(RespawnAnchorCharges::Num4)) {
				return 15;
			} else if block.properties.contains(&Property::RespawnAnchorCharges(RespawnAnchorCharges::Num3)) {
				return 11;
			} else {
				return 0;
			}
		}
		Type::CopperBulbBlock => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::CopperBulbBlockPowered(CopperBulbBlockPowered::True)) {
				return 15;
			} else {
				return 0;
			}
		}
		Type::CaveVines => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::CaveVinesBerries(CaveVinesBerries::True)) {
				return 14;
			} else {
				return 0;
			}
		}
		Type::Torch => 14,
		Type::WallTorch => 14,
		Type::EndRod => 14,
		Type::Furnace => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::FurnaceLit(FurnaceLit::True)) {
				return 13;
			} else {
				return 0;
			}
		}
		Type::BlastFurnace => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::BlastFurnaceLit(BlastFurnaceLit::True)) {
				return 13;
			} else {
				return 0;
			}
		}
		Type::Smoker => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::SmokerLit(SmokerLit::True)) {
				return 13;
			} else {
				return 0;
			}
		}
		Type::Vault => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::VaultVaultState(VaultVaultState::Active)) {
				return 12;
			} else {
				return 0;
			}
		}
		Type::Candle => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::CandleCandles(CandleCandles::Num4))
				&& block.properties.contains(&Property::CandleLit(CandleLit::True))
			{
				return 12;
			} else {
				return 0;
			}
		}
		Type::NetherPortal => 11,
		Type::CryingObsidian => 10,
		Type::SoulFire => 10,
		Type::RedstoneOre => {
			let block = data::blocks::get_block_state_from_block_state_id(block_state_id);
			if block.properties.contains(&Property::RedstoneOreLit(RedstoneOreLit::True)) {
				return 9;
			} else {
				return 0;
			}
		}
		Type::EnchantmentTable => 7,
		Type::EnderChest => 7,
		Type::RedstoneTorch => 7,
		Type::RedstoneWallTorch => 7,
		Type::Magma => 3,
		Type::BrewingStand => 1,
		Type::DragonEgg => 1,
		Type::EndPortalFrame => 1,
		_ => 0,
	}
}
