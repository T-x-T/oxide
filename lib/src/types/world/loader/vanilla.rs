use flate2::Compression;
use flate2::read::{GzDecoder, ZlibDecoder};
use flate2::write::{GzEncoder, ZlibEncoder};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::SeekFrom;
use std::io::prelude::*;
use std::path::PathBuf;
use std::str::FromStr;

use crate::NbtTag;

use super::*;

#[derive(Debug)]
pub struct Loader {
	pub path: PathBuf,
}

impl super::InnerWorldLoader for Loader {}

impl super::WorldLoader for Loader {
	fn load_chunk(&self, x: i32, z: i32, block_states: &HashMap<String, Block>, dimension_name: &str) -> Chunk {
		let chunk_sections = if dimension_name == "minecraft:overworld" { 24 } else { 16 };
		let region = chunk_to_region(x, z);

		let mut region_file_path = self.path.clone();
		region_file_path.push(PathBuf::from_str("dimensions/minecraft").unwrap());
		region_file_path.push(PathBuf::from_str(dimension_name.replace("minecraft:", "").as_str()).unwrap());
		region_file_path.push(PathBuf::from_str("region").unwrap());
		region_file_path.push(PathBuf::from_str(format!("r.{}.{}.mca", region.0, region.1).as_str()).unwrap());

		if !fs::exists(&region_file_path).unwrap() {
			return Chunk::new(x, z, chunk_sections);
		}

		let mut region_file = File::open(region_file_path).unwrap();

		let chunk_pos_in_header = 4 * ((x & 31) + (z & 31) * 32);
		region_file.seek(SeekFrom::Start(chunk_pos_in_header as u64)).unwrap();
		let mut chunk_location_bytes = vec![0; 3];
		region_file.read_exact(&mut chunk_location_bytes).unwrap();
		let chunk_offset = i32::from_be_bytes([0, chunk_location_bytes[0], chunk_location_bytes[1], chunk_location_bytes[2]]) * 4096;

		region_file.seek(SeekFrom::Start(chunk_pos_in_header as u64 + 3)).unwrap();
		let mut chunk_length_padded_bytes = vec![0];
		region_file.read_exact(&mut chunk_length_padded_bytes).unwrap();
		let chunk_length_padded = chunk_length_padded_bytes[0] as i32 * 4096;

		if chunk_offset == 0 && chunk_length_padded == 0 {
			return Chunk::new(x, z, chunk_sections);
		}

		region_file.seek(SeekFrom::Start(chunk_offset as u64)).unwrap();
		let mut actual_chunk_length_bytes = vec![0; 4];
		region_file.read_exact(&mut actual_chunk_length_bytes).unwrap();
		let actual_chunk_length = i32::from_be_bytes([
			actual_chunk_length_bytes[0],
			actual_chunk_length_bytes[1],
			actual_chunk_length_bytes[2],
			actual_chunk_length_bytes[3],
		]);

		region_file.seek(SeekFrom::Start(chunk_offset as u64 + 4)).unwrap();
		let mut compression_scheme_bytes = vec![0];
		region_file.read_exact(&mut compression_scheme_bytes).unwrap();
		let compression_scheme = compression_scheme_bytes[0];

		region_file.seek(SeekFrom::Start(chunk_offset as u64 + 5)).unwrap();
		let mut compressed_data = vec![0; (actual_chunk_length - 1) as usize];
		region_file.read_exact(&mut compressed_data).unwrap();
		let mut uncompressed_data: Vec<u8> = Vec::new();
		if compression_scheme == 2 {
			let mut decoder: ZlibDecoder<&[u8]> = ZlibDecoder::new(compressed_data.as_slice());
			decoder.read_to_end(&mut uncompressed_data).unwrap();
		} else {
			panic!("unknown chunk compression scheme {compression_scheme}");
		}

		let chunk_nbt = crate::deserialize::nbt_disk(&mut uncompressed_data).unwrap();

		if chunk_nbt.get_child("Status").unwrap().as_string() != "minecraft:full" {
			return Chunk::new(x, z, chunk_sections);
		}

		let mut heightmap_motion_blocking: Vec<i16> = Vec::new();
		let mut heightmap_motion_blocking_no_leaves: Vec<i16> = Vec::new();
		let mut heightmap_ocean_floor: Vec<i16> = Vec::new();
		let mut heightmap_world_surface: Vec<i16> = Vec::new();

		let default = NbtTag::TagCompound(String::new(), Vec::new());
		let offset = if chunk_sections == 24 { -65 } else { -1 };
		for heightmap in chunk_nbt.get_child("Heightmaps").unwrap_or(&default).as_tag_compound() {
			let tag_name = heightmap.get_description();
			let mut heightmap_data_parsed: Vec<i16> = Vec::new();
			for val in heightmap.as_long_array() {
				heightmap_data_parsed.push((val & 0b00000000_00000000_00000000_00000000_00000000_00000000_00000001_11111111) as i16 + offset);
				heightmap_data_parsed
					.push(((val & 0b00000000_00000000_00000000_00000000_00000000_00000011_11111110_00000000) >> 9) as i16 + offset);
				heightmap_data_parsed
					.push(((val & 0b00000000_00000000_00000000_00000000_00000111_11111100_00000000_00000000) >> 18) as i16 + offset);
				heightmap_data_parsed
					.push(((val & 0b00000000_00000000_00000000_00001111_11111000_00000000_00000000_00000000) >> 27) as i16 + offset);
				if heightmap_data_parsed.len() == 256 {
					break;
				}
				heightmap_data_parsed
					.push(((val & 0b00000000_00000000_00011111_11110000_00000000_00000000_00000000_00000000) >> 36) as i16 + offset);
				heightmap_data_parsed
					.push(((val & 0b00000000_00111111_11100000_00000000_00000000_00000000_00000000_00000000) >> 45) as i16 + offset);
				heightmap_data_parsed
					.push(((val as u64 & 0b01111111_11000000_00000000_00000000_00000000_00000000_00000000_00000000) >> 54) as i16 + offset);
			}

			match tag_name {
				"MOTION_BLOCKING" => heightmap_motion_blocking = heightmap_data_parsed,
				"MOTION_BLOCKING_NO_LEAVES" => heightmap_motion_blocking_no_leaves = heightmap_data_parsed,
				"OCEAN_FLOOR" => heightmap_ocean_floor = heightmap_data_parsed,
				"WORLD_SURFACE" => heightmap_world_surface = heightmap_data_parsed,
				_ => println!("encountered unknown heightmap type {tag_name}"),
			};
		}

		let biome_ids = data::biomes::get_biome_ids();

		let mut sections: Vec<super::ChunkSection> = Vec::new();
		for x in chunk_nbt.get_child("sections").unwrap().as_list() {
			//My test world has one chunk like that, idk if thats a normal occurence
			if x.get_child("Y").unwrap().as_byte() as i8 == -5 {
				continue;
			}

			let block_light_nbt = x.get_child("BlockLight");
			let mut block_lights: Vec<u8> = Vec::new();
			if let Some(block_light_nbt) = block_light_nbt {
				block_lights = block_light_nbt.as_byte_array();
			}
			let sky_light_nbt = x.get_child("SkyLight");
			let mut sky_lights: Vec<u8> = Vec::new();
			if let Some(sky_light_nbt) = sky_light_nbt {
				sky_lights = sky_light_nbt.as_byte_array();
			}


			let Some(biome_palette) = x.get_child("biomes") else {
				continue;
			};

			let biome_palette = biome_palette.get_child("palette").unwrap().as_list();

			let mut biomes: Vec<u8> = Vec::new();
			if biome_palette.len() == 1 {
				biomes = vec![*biome_ids.get(biome_palette[0].as_string()).unwrap(); 64];
			} else {
				let biomes_bits_per_entry = match biome_palette.len() {
					0..=2 => 1,
					3..=4 => 2,
					5..=8 => 3,
					9..=16 => 4,
					17..=32 => 5,
					_ => 6,
				};

				let long_array = x.get_child("biomes").unwrap().get_child("data").unwrap().as_long_array();
				let entries_per_long = 64 / biomes_bits_per_entry;
				for value in long_array {
					for i in 0..entries_per_long {
						if biomes.len() == 64 {
							break;
						}
						let entry = (value as u64) << (64 - (biomes_bits_per_entry * (i + 1))) >> (64 - biomes_bits_per_entry);
						let biome_id = *biome_ids.get(biome_palette[entry as usize].as_string()).unwrap();
						biomes.push(biome_id);
					}
				}
			}

			let block_palette = x.get_child("block_states").unwrap().get_child("palette").unwrap().as_list();
			let block_palette_properties: Vec<Vec<(String, String)>> = block_palette
				.iter()
				.map(|x| {
					x.get_child("Properties")
						.unwrap_or(&crate::NbtTag::TagCompound(String::new(), vec![]))
						.get_compound_children()
						.iter()
						.map(|x| (x.get_description().to_string(), x.as_string().to_string()))
						.collect()
				})
				.collect();
			let block_palette_block_name: Vec<&str> = block_palette.iter().map(|x| x.get_child("Name").unwrap().as_string()).collect();
			let block_palette_state_id: Vec<u16> = block_palette
				.iter()
				.enumerate()
				.map(|(i, _)| data::blocks::get_block_state_id_from_raw(block_states, block_palette_block_name[i], &block_palette_properties[i]))
				.collect();

			let mut blocks: Vec<u16> = Vec::new();
			if block_palette.len() == 1 {
				let block_name = block_palette[0].get_child("Name").unwrap().as_string();
				if block_name == "minecraft:air" {
					blocks = vec![];
				} else {
					let block = block_states.get(block_palette[0].get_child("Name").unwrap().as_string()).unwrap();
					blocks = vec![block.states[block.default_state].id; 4096];
				}
			} else {
				let blocks_bits_per_entry = match block_palette.len() {
					0..=16 => 4,
					17..=32 => 5,
					33..=64 => 6,
					65..=128 => 7,
					129..=256 => 8,
					257..=512 => 9,
					513..=1024 => 10,
					1025..=2048 => 11,
					_ => 12,
				};

				let long_array = x.get_child("block_states").unwrap().get_child("data").unwrap().as_long_array();
				let entries_per_long = 64 / blocks_bits_per_entry;
				for value in long_array {
					for i in 0..entries_per_long {
						if blocks.len() == 4096 {
							break;
						}
						let entry = (value as u64) << (64 - (blocks_bits_per_entry * (i + 1))) >> (64 - blocks_bits_per_entry);

						let block_state_id = block_palette_state_id[entry as usize];
						blocks.push(block_state_id);
					}
				}
			}

			sections.push(ChunkSection { blocks, biomes, sky_lights, block_lights });
		}

		let mut block_entities: Vec<BlockEntity> = Vec::new();
		if chunk_nbt.get_child("block_entities").is_some() {
			for block_entity in chunk_nbt.get_child("block_entities").unwrap().as_list() {
				let res = block_entity.try_into();
				if let Ok(res) = res {
					block_entities.push(res);
				} else {
					println!("tried to load an unkown blockentity from disk, skipping it: {:?}", res.err());
				}
			}
		}


		return Chunk {
			x: chunk_nbt.get_child("xPos").unwrap().as_int(),
			z: chunk_nbt.get_child("zPos").unwrap().as_int(),
			last_update: chunk_nbt.get_child("LastUpdate").unwrap_or(&NbtTag::Long(String::new(), 0)).as_long(),
			inhabited_time: chunk_nbt.get_child("InhabitedTime").unwrap_or(&NbtTag::Long(String::new(), 0)).as_long(),
			is_light_on: chunk_nbt.get_child("isLightOn").unwrap_or(&NbtTag::Byte(String::new(), 1)).as_byte() == 1,
			sections,
			modified: false,
			block_entities,
			keep_loaded_for_ticks: 20 * 60,
			heightmap_motion_blocking,
			heightmap_motion_blocking_no_leaves,
			heightmap_ocean_floor,
			heightmap_world_surface,
		};
	}

	fn load_entities_in_chunk(&self, x: i32, z: i32, entity_id_manager: &EntityIdManager, dimension_name: &str) -> Vec<Entity> {
		let mut output: Vec<Entity> = Vec::new();

		let region = chunk_to_region(x, z);

		let mut region_file_path = self.path.clone();
		region_file_path.push(PathBuf::from_str("dimensions/minecraft").unwrap());
		region_file_path.push(PathBuf::from_str(dimension_name.replace("minecraft:", "").as_str()).unwrap());
		region_file_path.push(PathBuf::from_str("entities").unwrap());
		region_file_path.push(PathBuf::from_str(format!("r.{}.{}.mca", region.0, region.1).as_str()).unwrap());

		if !fs::exists(&region_file_path).unwrap() {
			return output;
		}

		let mut region_file = File::open(region_file_path).unwrap();

		let chunk_pos_in_header = 4 * ((x & 31) + (z & 31) * 32);
		region_file.seek(SeekFrom::Start(chunk_pos_in_header as u64)).unwrap();
		let mut chunk_location_bytes = vec![0; 3];
		let Ok(_) = region_file.read_exact(&mut chunk_location_bytes) else {
			return output;
		};
		let chunk_offset = i32::from_be_bytes([0, chunk_location_bytes[0], chunk_location_bytes[1], chunk_location_bytes[2]]) * 4096;

		region_file.seek(SeekFrom::Start(chunk_pos_in_header as u64 + 3)).unwrap();
		let mut chunk_length_padded_bytes = vec![0];
		region_file.read_exact(&mut chunk_length_padded_bytes).unwrap();
		let chunk_length_padded = chunk_length_padded_bytes[0] as i32 * 4096;

		if chunk_offset == 0 && chunk_length_padded == 0 {
			return output;
		}

		region_file.seek(SeekFrom::Start(chunk_offset as u64)).unwrap();
		let mut actual_chunk_length_bytes = vec![0; 4];
		region_file.read_exact(&mut actual_chunk_length_bytes).unwrap();
		let actual_chunk_length = i32::from_be_bytes([
			actual_chunk_length_bytes[0],
			actual_chunk_length_bytes[1],
			actual_chunk_length_bytes[2],
			actual_chunk_length_bytes[3],
		]);

		region_file.seek(SeekFrom::Start(chunk_offset as u64 + 4)).unwrap();
		let mut compression_scheme_bytes = vec![0];
		region_file.read_exact(&mut compression_scheme_bytes).unwrap();
		let compression_scheme = compression_scheme_bytes[0];

		region_file.seek(SeekFrom::Start(chunk_offset as u64 + 5)).unwrap();
		let mut compressed_data = vec![0; (actual_chunk_length - 1) as usize];
		region_file.read_exact(&mut compressed_data).unwrap();
		let mut uncompressed_data: Vec<u8> = Vec::new();
		if compression_scheme == 2 {
			let mut decoder: ZlibDecoder<&[u8]> = ZlibDecoder::new(compressed_data.as_slice());
			decoder.read_to_end(&mut uncompressed_data).unwrap();
		} else {
			panic!("unknown entities chunk compression scheme {compression_scheme}");
		}

		let chunk_nbt = crate::deserialize::nbt_disk(&mut uncompressed_data).unwrap();

		if chunk_nbt.get_child("Entities").is_none() {
			return output;
		}

		for entity in chunk_nbt.get_child("Entities").unwrap().as_list() {
			let Some(entity_type) = entity.get_child("id") else {
				continue;
			};
			let entity_type = entity_type.as_string();

			match entity_type {
				"minecraft:armadillo" => output.push(Entity::Armadillo(crate::entity::Armadillo::from_nbt(entity, entity_id_manager))),
				"minecraft:cat" => output.push(Entity::Cat(crate::entity::Cat::from_nbt(entity, entity_id_manager))),
				"minecraft:chest_minecart" => output.push(Entity::ChestMinecart(crate::entity::ChestMinecart::from_nbt(entity, entity_id_manager))),
				"minecraft:chicken" => output.push(Entity::Chicken(crate::entity::Chicken::from_nbt(entity, entity_id_manager))),
				"minecraft:cow" => output.push(Entity::Cow(crate::entity::Cow::from_nbt(entity, entity_id_manager))),
				"minecraft:creeper" => output.push(Entity::Creeper(crate::entity::Creeper::from_nbt(entity, entity_id_manager))),
				"minecraft:donkey" => output.push(Entity::Donkey(crate::entity::Donkey::from_nbt(entity, entity_id_manager))),
				"minecraft:horse" => output.push(Entity::Horse(crate::entity::Horse::from_nbt(entity, entity_id_manager))),
				"minecraft:item" => output.push(Entity::Item(crate::entity::ItemEntity::from_nbt(entity, entity_id_manager))),
				"minecraft:parrot" => output.push(Entity::Parrot(crate::entity::Parrot::from_nbt(entity, entity_id_manager))),
				"minecraft:pig" => output.push(Entity::Pig(crate::entity::Pig::from_nbt(entity, entity_id_manager))),
				"minecraft:rabbit" => output.push(Entity::Rabbit(crate::entity::Rabbit::from_nbt(entity, entity_id_manager))),
				"minecraft:sheep" => output.push(Entity::Sheep(crate::entity::Sheep::from_nbt(entity, entity_id_manager))),
				"minecraft:ender_dragon" => {
					entity_id_manager.advance_by(8);
					output.push(Entity::EnderDragon(crate::entity::EnderDragon::from_nbt(entity, entity_id_manager)))
				}
				"minecraft:end_crystal" => output.push(Entity::EndCrystal(crate::entity::EndCrystal::from_nbt(entity, entity_id_manager))),
				"minecraft:zombie" => output.push(Entity::Zombie(crate::entity::Zombie::from_nbt(entity, entity_id_manager))),
				"minecraft:skeleton" => output.push(Entity::Skeleton(crate::entity::Skeleton::from_nbt(entity, entity_id_manager))),
				"minecraft:arrow" => output.push(Entity::Arrow(crate::entity::Arrow::from_nbt(entity, entity_id_manager))),
				"minecraft:blaze" => output.push(Entity::Blaze(crate::entity::Blaze::from_nbt(entity, entity_id_manager))),
				"minecraft:enderman" => output.push(Entity::Enderman(crate::entity::Enderman::from_nbt(entity, entity_id_manager))),
				"minecraft:spider" => output.push(Entity::Spider(crate::entity::Spider::from_nbt(entity, entity_id_manager))),
				"minecraft:zombified_piglin" => {
					output.push(Entity::ZombifiedPiglin(crate::entity::ZombifiedPiglin::from_nbt(entity, entity_id_manager)))
				}
				"minecraft:eye_of_ender" => output.push(Entity::EyeOfEnder(crate::entity::EyeOfEnder::from_nbt(entity, entity_id_manager))),
				_ => println!("tried loading unknown entity {entity_type} from disk"),
			};
		}

		return output;
	}

	fn is_initialized(&self) -> bool {
		let mut level_dat_path = self.path.clone();
		level_dat_path.push(PathBuf::from_str("level.dat").unwrap());
		return std::fs::exists(level_dat_path).unwrap();
	}

	fn save_to_disk(
		&self,
		chunks: &HashMap<(i32, i32), Chunk>,
		dimension: &Dimension,
		block_states: &HashMap<String, Block>,
		dimension_name: &str,
	) {
		println!("start saving dimension {dimension_name} with {} chunks to disk", chunks.len());
		let mut regions: HashMap<(i32, i32), Vec<&Chunk>> = HashMap::new();
		for chunk in chunks.values() {
			let region = chunk_to_region(chunk.x, chunk.z);
			if chunk.modified {
				regions.entry(region).or_default().push(chunk);
			}
		}
		println!("there are {} regions to save", regions.len());
		for region in regions {
			let now = std::time::Instant::now();
			save_region_to_disk(region.0, region.1.as_slice(), self.path.clone(), block_states, dimension_name);
			save_entity_region_to_disk(region.0, region.1.as_slice(), dimension, self.path.clone(), dimension_name);
			println!("saved region {:?} in {:.2?}", region.0, now.elapsed());
		}
	}

	fn get_default_spawn_location(&self) -> BlockPosition {
		let mut level_dat_path = self.path.clone();
		level_dat_path.push(PathBuf::from_str("level.dat").unwrap());

		let mut file = File::open(&level_dat_path).unwrap();

		let mut compressed_file_content: Vec<u8> = Vec::new();
		file.read_to_end(&mut compressed_file_content).unwrap();

		let mut file_content: Vec<u8> = Vec::new();
		let mut decoder: GzDecoder<&[u8]> = GzDecoder::new(compressed_file_content.as_slice());
		decoder.read_to_end(&mut file_content).unwrap();

		let level_data = crate::deserialize::nbt_disk(&mut file_content).unwrap();

		if level_data.get_child("Data").unwrap().get_child("SpawnX").is_some() {
			return BlockPosition {
				x: level_data.get_child("Data").unwrap().get_child("SpawnX").unwrap().as_int(),
				y: level_data.get_child("Data").unwrap().get_child("SpawnY").unwrap().as_int() as i16,
				z: level_data.get_child("Data").unwrap().get_child("SpawnZ").unwrap().as_int(),
			};
		} else {
			return BlockPosition {
				x: level_data.get_child("Data").unwrap().get_child("spawn").unwrap().get_child("pos").unwrap().as_int_array()[0],
				y: level_data.get_child("Data").unwrap().get_child("spawn").unwrap().get_child("pos").unwrap().as_int_array()[1] as i16,
				z: level_data.get_child("Data").unwrap().get_child("spawn").unwrap().get_child("pos").unwrap().as_int_array()[2],
			};
		}
	}

	fn get_world_age(&self) -> i64 {
		let mut world_clocks_path = self.path.clone();
		world_clocks_path.push(PathBuf::from_str("data/minecraft/world_clocks.dat").unwrap());

		let Ok(mut file) = File::open(&world_clocks_path) else {
			return 0;
		};

		let mut compressed_file_content: Vec<u8> = Vec::new();
		file.read_to_end(&mut compressed_file_content).unwrap();

		let mut file_content: Vec<u8> = Vec::new();
		let mut decoder: GzDecoder<&[u8]> = GzDecoder::new(compressed_file_content.as_slice());
		decoder.read_to_end(&mut file_content).unwrap();

		let level_data = crate::deserialize::nbt_disk(&mut file_content).unwrap();

		let default = NbtTag::default();
		return level_data
			.get_child("data")
			.unwrap_or(&default)
			.get_child("minecraft:overworld")
			.unwrap_or(&default)
			.get_child("total_ticks")
			.unwrap_or(&NbtTag::Long("total_ticks".to_string(), 0))
			.as_long();
	}

	fn get_time(&self) -> i64 {
		let mut world_clocks_path = self.path.clone();
		world_clocks_path.push(PathBuf::from_str("data/minecraft/world_clocks.dat").unwrap());

		let Ok(mut file) = File::open(&world_clocks_path) else {
			return 0;
		};

		let mut compressed_file_content: Vec<u8> = Vec::new();
		file.read_to_end(&mut compressed_file_content).unwrap();

		let mut file_content: Vec<u8> = Vec::new();
		let mut decoder: GzDecoder<&[u8]> = GzDecoder::new(compressed_file_content.as_slice());
		decoder.read_to_end(&mut file_content).unwrap();

		let level_data = crate::deserialize::nbt_disk(&mut file_content).unwrap();

		let default = NbtTag::default();
		return level_data
			.get_child("data")
			.unwrap_or(&default)
			.get_child("minecraft:overworld")
			.unwrap_or(&default)
			.get_child("Time")
			.unwrap_or(&NbtTag::Long("Time".to_string(), 0))
			.as_long();
	}

	fn get_ender_dragon_state(&self) -> (bool, Option<u128>) {
		let mut ender_dragon_fight_path = self.path.clone();
		ender_dragon_fight_path.push(PathBuf::from_str("data/minecraft/ender_dragon_fight.dat").unwrap());

		let Ok(mut file) = File::open(&ender_dragon_fight_path) else {
			return (false, None);
		};

		let mut compressed_file_content: Vec<u8> = Vec::new();
		file.read_to_end(&mut compressed_file_content).unwrap();

		let mut file_content: Vec<u8> = Vec::new();
		let mut decoder: GzDecoder<&[u8]> = GzDecoder::new(compressed_file_content.as_slice());
		decoder.read_to_end(&mut file_content).unwrap();

		let level_data = crate::deserialize::nbt_disk(&mut file_content).unwrap();

		let default = NbtTag::default();
		let dragon_killed = level_data.get_child("data").unwrap_or(&default).get_child("dragon_killed").unwrap_or(&default).as_byte() == 1;
		let has_dragon_uuid = level_data.get_child("data").unwrap_or(&default).get_child("dragon_uuid").is_some();
		let dragon_uuid = if has_dragon_uuid {
			Some(
				level_data
					.get_child("data")
					.unwrap_or(&default)
					.get_child("dragon_uuid")
					.unwrap_or(&default)
					.as_int_array()
					.into_iter()
					.enumerate()
					.map(|x| (x.1 as u128) << (32 * (3 - x.0)))
					.reduce(|a, b| a | b)
					.unwrap(),
			)
		} else {
			None
		};

		return (dragon_killed, dragon_uuid);
	}

	fn write_level_dat(
		&self,
		default_spawn_location: BlockPosition,
		world_age: i64,
		time: i64,
		dragon_killed: bool,
		dragon_uuid: Option<u128>,
	) {
		let mut data_directory = self.path.clone();
		data_directory.push(PathBuf::from_str("data/minecraft").unwrap());
		if !data_directory.is_dir() {
			std::fs::DirBuilder::new().recursive(true).create(data_directory).unwrap();
		}

		let mut level_dat_path = self.path.clone();
		level_dat_path.push(PathBuf::from_str("level.dat").unwrap());

		let mut world_clocks_path = self.path.clone();
		world_clocks_path.push(PathBuf::from_str("data/minecraft/world_clocks.dat").unwrap());

		let mut ender_dragon_fight_path = self.path.clone();
		ender_dragon_fight_path.push(PathBuf::from_str("data/minecraft/ender_dragon_fight.dat").unwrap());

		let mut level_file = OpenOptions::new().read(true).write(true).truncate(true).create(true).open(level_dat_path).unwrap();
		let mut world_clocks_file = OpenOptions::new().read(true).write(true).truncate(true).create(true).open(world_clocks_path).unwrap();
		let mut ender_dragon_fight_file =
			OpenOptions::new().read(true).write(true).truncate(true).create(true).open(ender_dragon_fight_path).unwrap();

		let level_data = NbtTag::Root(vec![NbtTag::TagCompound(
			"Data".to_string(),
			vec![
				NbtTag::Int("SpawnX".to_string(), default_spawn_location.x),
				NbtTag::Int("SpawnY".to_string(), default_spawn_location.y as i32),
				NbtTag::Int("SpawnZ".to_string(), default_spawn_location.z),
				NbtTag::Long("Time".to_string(), time),
			],
		)]);

		let world_clocks_data = NbtTag::Root(vec![
			NbtTag::TagCompound(
				"data".to_string(),
				vec![NbtTag::TagCompound(
					"minecraft:overworld".to_string(),
					vec![
						NbtTag::Byte("paused".to_string(), 0),
						NbtTag::Long("total_ticks".to_string(), world_age),
						NbtTag::Long("Time".to_string(), time),
					],
				)],
			),
			NbtTag::Int("DataVersion".to_string(), 4772),
		]);

		let mut ender_dragon_fight_nbt = vec![NbtTag::Byte("dragon_killed".to_string(), if dragon_killed { 1 } else { 0 })];
		if let Some(dragon_uuid) = dragon_uuid {
			ender_dragon_fight_nbt.push(NbtTag::IntArray(
				"dragon_uuid".to_string(),
				vec![
					(dragon_uuid >> 96) as i32,
					(dragon_uuid << 32 >> 96) as i32,
					(dragon_uuid << 64 >> 96) as i32,
					(dragon_uuid << 96 >> 96) as i32,
				],
			));
		}
		let ender_dragon_fight_data =
			NbtTag::Root(vec![NbtTag::TagCompound("data".to_string(), ender_dragon_fight_nbt), NbtTag::Int("DataVersion".to_string(), 4772)]);

		let mut uncompressed_data = crate::serialize::nbt_disk(level_data);
		let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
		encoder.write_all(uncompressed_data.as_mut_slice()).unwrap();
		let compressed_data = encoder.finish().unwrap();
		level_file.write_all(&compressed_data).unwrap();
		level_file.flush().unwrap();

		let mut uncompressed_data = crate::serialize::nbt_disk(world_clocks_data);
		let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
		encoder.write_all(uncompressed_data.as_mut_slice()).unwrap();
		let compressed_data = encoder.finish().unwrap();
		world_clocks_file.write_all(&compressed_data).unwrap();
		world_clocks_file.flush().unwrap();

		let mut uncompressed_data = crate::serialize::nbt_disk(ender_dragon_fight_data);
		let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
		encoder.write_all(uncompressed_data.as_mut_slice()).unwrap();
		let compressed_data = encoder.finish().unwrap();
		ender_dragon_fight_file.write_all(&compressed_data).unwrap();
		ender_dragon_fight_file.flush().unwrap();
	}
}


fn save_entity_region_to_disk(region: (i32, i32), chunks: &[&Chunk], dimension: &Dimension, path: PathBuf, dimension_name: &str) {
	let mut locations_table = [(0u32, 0u8); 1024];
	let mut timestamps_table = [0u32; 1024];
	const EMPTY_CHUNK_DATA: Option<Vec<u8>> = None;
	let mut chunk_data: [Option<Vec<u8>>; 1024] = [EMPTY_CHUNK_DATA; 1024];

	let mut region_file_path = path;
	region_file_path.push(PathBuf::from_str("dimensions/minecraft").unwrap());
	region_file_path.push(PathBuf::from_str(dimension_name.replace("minecraft:", "").as_str()).unwrap());
	region_file_path.push(PathBuf::from_str("entities").unwrap());
	region_file_path.push(PathBuf::from_str(format!("r.{}.{}.mca", region.0, region.1).as_str()).unwrap());

	if fs::exists(&region_file_path).unwrap() {
		let mut region_file = File::open(&region_file_path).unwrap();

		let mut read_file_bytes: Vec<u8> = Vec::new();
		region_file.read_to_end(&mut read_file_bytes).unwrap();

		for i in 0..1024 {
			locations_table[i] = (
				u32::from_be_bytes([0, read_file_bytes[i * 4], read_file_bytes[(i * 4) + 1], read_file_bytes[(i * 4) + 2]]),
				read_file_bytes[(i * 4) + 3],
			);
			timestamps_table[i] = u32::from_be_bytes([
				read_file_bytes[(i * 4) + 1024],
				read_file_bytes[(i * 4) + 1025],
				read_file_bytes[(i * 4) + 1026],
				read_file_bytes[(i * 4) + 1027],
			]);
		}

		locations_table.iter().enumerate().filter(|(_i, (offset, length))| *offset != 0 && *length != 0).for_each(|(i, (offset, length))| {
			chunk_data[i] = Some(read_file_bytes[(*offset as usize * 4096)..(*offset as usize * 4096 + *length as usize * 4096)].to_vec())
		});
	}

	for chunk in chunks {
		let entities_in_chunk = dimension.get_entities_in_chunk(chunk.x, chunk.z);
		let chunk_nbt_tags: Vec<NbtTag> = vec![
			NbtTag::Int("DataVersion".to_string(), 4440),
			NbtTag::IntArray("Position".to_string(), vec![chunk.x, chunk.z]),
			NbtTag::List("Entities".to_string(), entities_in_chunk.iter().map(|x| x.to_nbt()).collect()),
		];

		let chunk_nbt = NbtTag::Root(chunk_nbt_tags);

		let mut uncompressed_chunk = crate::serialize::nbt_disk(chunk_nbt);
		let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
		encoder.write_all(uncompressed_chunk.as_mut_slice()).unwrap();
		let mut compressed_chunk = encoder.finish().unwrap();
		let length = (compressed_chunk.len() + 1) as i32;

		let mut chunk_bytes: Vec<u8> = length.to_be_bytes().to_vec();
		chunk_bytes.push(2);
		chunk_bytes.append(&mut compressed_chunk);

		let rounded_chunk_len = ((chunk_bytes.len() - 1) / 4096) + 1;
		let mut padding: Vec<u8> = (0..(rounded_chunk_len * 4096) - chunk_bytes.len()).map(|_| 0).collect();
		chunk_bytes.append(&mut padding);

		assert!(rounded_chunk_len <= 255);
		assert_eq!(chunk_bytes.len() % 4096, 0);

		let chunk_index = (chunk.x & 31) + (chunk.z & 31) * 32;
		locations_table[chunk_index as usize].1 = rounded_chunk_len as u8;
		chunk_data[chunk_index as usize] = Some(chunk_bytes);
	}

	let mut first_chunk = true;
	let mut last_chunk_offset = 0;
	let mut last_chunk_len = 0;

	#[allow(clippy::needless_range_loop)] //tried to implement this but it broke so idk man
	for i in 0..locations_table.len() {
		if locations_table[i].1 == 0 {
			locations_table[i] = (0, 0);
			continue;
		}

		if first_chunk {
			locations_table[i].0 = 2;
			first_chunk = false;
		} else {
			locations_table[i].0 = last_chunk_offset + last_chunk_len as u32;
		}

		last_chunk_offset = locations_table[i].0;
		last_chunk_len = locations_table[i].1;
	}

	if !region_file_path.parent().unwrap().exists() {
		std::fs::create_dir(region_file_path.clone().parent().unwrap()).unwrap();
	}

	let mut file = OpenOptions::new().read(true).write(true).truncate(true).create(true).open(region_file_path).unwrap();

	let mut output: Vec<u8> = Vec::new();
	for location in locations_table {
		output.push(location.0.to_be_bytes()[1]);
		output.push(location.0.to_be_bytes()[2]);
		output.push(location.0.to_be_bytes()[3]);
		output.push(location.1);
	}
	for timestamp in timestamps_table {
		output.append(&mut timestamp.to_be_bytes().to_vec());
	}
	chunk_data.into_iter().flatten().for_each(|mut x| output.append(&mut x));

	file.write_all(&output).unwrap();
	file.flush().unwrap();
}

fn save_region_to_disk(region: (i32, i32), chunks: &[&Chunk], path: PathBuf, block_states: &HashMap<String, Block>, dimension_name: &str) {
	let mut locations_table = [(0u32, 0u8); 1024];
	let mut timestamps_table = [0u32; 1024];
	const EMPTY_CHUNK_DATA: Option<Vec<u8>> = None;
	let mut chunk_data: [Option<Vec<u8>>; 1024] = [EMPTY_CHUNK_DATA; 1024];

	let mut region_file_path = path;
	region_file_path.push(PathBuf::from_str("dimensions/minecraft").unwrap());
	region_file_path.push(PathBuf::from_str(dimension_name.replace("minecraft:", "").as_str()).unwrap());
	region_file_path.push(PathBuf::from_str("region").unwrap());
	region_file_path.push(PathBuf::from_str(format!("r.{}.{}.mca", region.0, region.1).as_str()).unwrap());

	if fs::exists(&region_file_path).unwrap() {
		let mut region_file = File::open(&region_file_path).unwrap();

		let mut read_file_bytes: Vec<u8> = Vec::new();
		region_file.read_to_end(&mut read_file_bytes).unwrap();

		for i in 0..1024 {
			locations_table[i] = (
				u32::from_be_bytes([0, read_file_bytes[i * 4], read_file_bytes[(i * 4) + 1], read_file_bytes[(i * 4) + 2]]),
				read_file_bytes[(i * 4) + 3],
			);
			timestamps_table[i] = u32::from_be_bytes([
				read_file_bytes[(i * 4) + 1024],
				read_file_bytes[(i * 4) + 1025],
				read_file_bytes[(i * 4) + 1026],
				read_file_bytes[(i * 4) + 1027],
			]);
		}

		locations_table.iter().enumerate().filter(|(_i, (offset, length))| *offset != 0 && *length != 0).for_each(|(i, (offset, length))| {
			chunk_data[i] = Some(read_file_bytes[(*offset as usize * 4096)..(*offset as usize * 4096 + *length as usize * 4096)].to_vec())
		});
	}

	for chunk in chunks {
		let mut chunk_nbt_tags = vec![
			NbtTag::String("Status".to_string(), "minecraft:full".to_string()),
			NbtTag::Int("xPos".to_string(), chunk.x),
			NbtTag::Int("yPos".to_string(), -4),
			NbtTag::Int("zPos".to_string(), chunk.z),
			NbtTag::Int("Dataversion".to_string(), 4325),
			NbtTag::Long("InhabitedTime".to_string(), chunk.inhabited_time),
			NbtTag::Long("LastUpdate".to_string(), chunk.last_update),
			NbtTag::Byte("isLightOn".to_string(), chunk.is_light_on as u8),
			NbtTag::TagCompound(
				"blending_data".to_string(),
				vec![NbtTag::Int("max_section".to_string(), 20), NbtTag::Int("min_section".to_string(), -4)],
			),
			NbtTag::List(
				"sections".to_string(),
				chunk
					.sections
					.iter()
					.enumerate()
					.map(|(i, section)| {
						let biome_palette: Vec<u8> = section.biomes.iter().copied().collect::<HashSet<u8>>().into_iter().collect();
						let biomes_bits_per_entry = match biome_palette.len() {
							0..=2 => 1,
							3..=4 => 2,
							5..=8 => 3,
							9..=16 => 4,
							17..=32 => 5,
							_ => 6,
						};

						let block_palette: Vec<u16> = if section.blocks.is_empty() {
							vec![0]
						} else {
							section.blocks.iter().copied().collect::<HashSet<u16>>().into_iter().collect()
						};
						let blocks_bits_per_entry = match block_palette.len() {
							0..=16 => 4,
							17..=32 => 5,
							33..=64 => 6,
							65..=128 => 7,
							129..=256 => 8,
							257..=512 => 9,
							513..=1024 => 10,
							1025..=2048 => 11,
							_ => 12,
						};

						let mut biome_data = vec![NbtTag::List(
							"palette".to_string(),
							biome_palette
								.iter()
								.map(|biome| {
									NbtListTag::String(
										data::biomes::get_biome_ids().into_iter().find(|(_, biome_id)| *biome_id == *biome).unwrap().0.to_string(),
									)
								})
								.collect(),
						)];

						if biome_palette.len() > 1 {
							biome_data.push(NbtTag::LongArray(
								"data".to_string(),
								section
									.biomes
									.iter()
									.map(|biome| biome_palette.iter().enumerate().find(|x| *x.1 == *biome).unwrap().0 as u8)
									.collect::<Vec<u8>>()
									.chunks(64 / biomes_bits_per_entry)
									.map(|byte_arr| {
										let mut long = 0u64;
										for byte in byte_arr {
											long >>= biomes_bits_per_entry;
											long += (*byte as u64) << (64 - biomes_bits_per_entry);
										}
										if 64 / biomes_bits_per_entry > byte_arr.len() {
											long >>= (64 / biomes_bits_per_entry - byte_arr.len()) * biomes_bits_per_entry;
										}
										long >>= 64 % biomes_bits_per_entry;
										return long as i64;
									})
									.collect(),
							))
						}

						let mut block_data = vec![NbtTag::List(
							"palette".to_string(),
							block_palette
								.iter()
								.map(|blockstate_id| {
									let block = block_states.iter().find(|x| x.1.states.iter().any(|x| x.id == *blockstate_id)).unwrap();
									let mut children = vec![NbtTag::String("Name".to_string(), block.0.clone())];

									if block.1.states.len() > 1 {
										children.push(NbtTag::TagCompound(
											"Properties".to_string(),
											data::blocks::get_raw_properties_from_block_state_id(block_states, *blockstate_id)
												.into_iter()
												.map(|x| NbtTag::String(x.0, x.1))
												.collect(),
										));
									}

									NbtListTag::TagCompound(children)
								})
								.collect(),
						)];

						if block_palette.len() > 1 {
							block_data.push(NbtTag::LongArray(
								"data".to_string(),
								section
									.blocks
									.iter()
									.map(|block| block_palette.iter().enumerate().find(|x| *x.1 == *block).unwrap().0 as u8)
									.collect::<Vec<u8>>()
									.chunks(64 / blocks_bits_per_entry)
									.map(|byte_arr| {
										let mut long = 0u64;
										for byte in byte_arr {
											long >>= blocks_bits_per_entry;
											long += (*byte as u64) << (64 - blocks_bits_per_entry);
										}
										if 64 / blocks_bits_per_entry > byte_arr.len() {
											long >>= (64 / blocks_bits_per_entry - byte_arr.len()) * blocks_bits_per_entry;
										}
										long >>= 64 % blocks_bits_per_entry;
										return long as i64;
									})
									.collect(),
							));
						}

						let mut nbt_arr = vec![
							NbtTag::Byte("Y".to_string(), (i as i8 - 4) as u8),
							NbtTag::TagCompound("biomes".to_string(), biome_data),
							NbtTag::TagCompound("block_states".to_string(), block_data),
						];

						if !section.block_lights.is_empty() {
							nbt_arr.push(NbtTag::ByteArray("BlockLight".to_string(), section.block_lights.clone()));
						}
						if !section.sky_lights.is_empty() {
							nbt_arr.push(NbtTag::ByteArray("SkyLight".to_string(), section.sky_lights.clone()));
						}

						return NbtListTag::TagCompound(nbt_arr);
					})
					.collect(),
			),
		];

		if !chunk.block_entities.is_empty() {
			let block_entities_nbt =
				NbtTag::List("block_entities".to_string(), chunk.block_entities.iter().map(|block_entity| block_entity.clone().into()).collect());

			chunk_nbt_tags.push(block_entities_nbt);
		}

		let mut heightmap_tags: Vec<NbtTag> = Vec::new();

		if !chunk.heightmap_motion_blocking.is_empty() {
			assert!(chunk.heightmap_motion_blocking.len() == 256);

			let mut output: Vec<i64> = Vec::new();

			let mut iteration = 0;
			for _ in 0..37 {
				let mut long = 0u64;
				for i in 0..7 {
					if iteration >= 256 {
						break;
					}

					let mut val = chunk.heightmap_motion_blocking[iteration];
					if chunk.sections.len() == 24 {
						val += 64;
					}
					let val = val as u16;
					long |= ((val & 0b00000001_11111111) as u64) << (9 * i);

					iteration += 1;
				}
				output.push(long as i64);
			}
			heightmap_tags.push(NbtTag::LongArray("MOTION_BLOCKING".to_string(), output));
		}
		if !chunk.heightmap_motion_blocking_no_leaves.is_empty() {
			assert!(chunk.heightmap_motion_blocking_no_leaves.len() == 256);

			let mut output: Vec<i64> = Vec::new();

			let mut iteration = 0;
			for _ in 0..37 {
				let mut long = 0u64;
				for i in 0..7 {
					if iteration >= 256 {
						break;
					}

					let mut val = chunk.heightmap_motion_blocking_no_leaves[iteration];
					if chunk.sections.len() == 24 {
						val += 64;
					}
					let val = val as u16;
					long |= ((val & 0b00000001_11111111) as u64) << (9 * i);

					iteration += 1;
				}
				output.push(long as i64);
			}
			heightmap_tags.push(NbtTag::LongArray("MOTION_BLOCKING_NO_LEAVES".to_string(), output));
		}
		if !chunk.heightmap_ocean_floor.is_empty() {
			assert!(chunk.heightmap_ocean_floor.len() == 256);

			let mut output: Vec<i64> = Vec::new();

			let mut iteration = 0;
			for _ in 0..37 {
				let mut long = 0u64;
				for i in 0..7 {
					if iteration >= 256 {
						break;
					}

					let mut val = chunk.heightmap_ocean_floor[iteration];
					if chunk.sections.len() == 24 {
						val += 64;
					}
					let val = val as u16;
					long |= ((val & 0b00000001_11111111) as u64) << (9 * i);

					iteration += 1;
				}
				output.push(long as i64);
			}
			heightmap_tags.push(NbtTag::LongArray("OCEAN_FLOOR".to_string(), output));
		}
		if !chunk.heightmap_world_surface.is_empty() {
			assert!(chunk.heightmap_world_surface.len() == 256);

			let mut output: Vec<i64> = Vec::new();

			let mut iteration = 0;
			for _ in 0..37 {
				let mut long = 0u64;
				for i in 0..7 {
					if iteration >= 256 {
						break;
					}

					let mut val = chunk.heightmap_world_surface[iteration];
					if chunk.sections.len() == 24 {
						val += 65;
					} else {
						val += 1;
					}
					let val = val as u16;
					long |= ((val & 0b00000001_11111111) as u64) << (9 * i);

					iteration += 1;
				}
				output.push(long as i64);
			}
			heightmap_tags.push(NbtTag::LongArray("WORLD_SURFACE".to_string(), output));
		}


		chunk_nbt_tags.push(NbtTag::TagCompound("Heightmaps".to_string(), heightmap_tags));

		let chunk_nbt = NbtTag::Root(chunk_nbt_tags);

		let mut uncompressed_chunk = crate::serialize::nbt_disk(chunk_nbt);
		let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
		encoder.write_all(uncompressed_chunk.as_mut_slice()).unwrap();
		let mut compressed_chunk = encoder.finish().unwrap();
		let length = (compressed_chunk.len() + 1) as i32;

		let mut chunk_bytes: Vec<u8> = length.to_be_bytes().to_vec();
		chunk_bytes.push(2);
		chunk_bytes.append(&mut compressed_chunk);

		let rounded_chunk_len = ((chunk_bytes.len() - 1) / 4096) + 1;
		let mut padding: Vec<u8> = (0..(rounded_chunk_len * 4096) - chunk_bytes.len()).map(|_| 0).collect();
		chunk_bytes.append(&mut padding);

		assert!(rounded_chunk_len <= 255);
		assert_eq!(chunk_bytes.len() % 4096, 0);

		let chunk_index = (chunk.x & 31) + (chunk.z & 31) * 32;
		locations_table[chunk_index as usize].1 = rounded_chunk_len as u8;
		chunk_data[chunk_index as usize] = Some(chunk_bytes);
	}

	let mut first_chunk = true;
	let mut last_chunk_offset = 0;
	let mut last_chunk_len = 0;

	#[allow(clippy::needless_range_loop)] //tried to implement this but it broke so idk man
	for i in 0..locations_table.len() {
		if locations_table[i].1 == 0 {
			locations_table[i] = (0, 0);
			continue;
		}

		if first_chunk {
			locations_table[i].0 = 2;
			first_chunk = false;
		} else {
			locations_table[i].0 = last_chunk_offset + last_chunk_len as u32;
		}

		last_chunk_offset = locations_table[i].0;
		last_chunk_len = locations_table[i].1;
	}

	if !fs::exists(region_file_path.parent().unwrap()).unwrap() {
		fs::create_dir_all(region_file_path.parent().unwrap()).unwrap();
	}
	let mut file = OpenOptions::new().read(true).write(true).truncate(true).create(true).open(region_file_path).unwrap();

	let mut output: Vec<u8> = Vec::new();
	for location in locations_table {
		output.push(location.0.to_be_bytes()[1]);
		output.push(location.0.to_be_bytes()[2]);
		output.push(location.0.to_be_bytes()[3]);
		output.push(location.1);
	}
	for timestamp in timestamps_table {
		output.append(&mut timestamp.to_be_bytes().to_vec());
	}
	chunk_data.into_iter().flatten().for_each(|mut x| output.append(&mut x));

	file.write_all(&output).unwrap();
	file.flush().unwrap();
}

fn chunk_to_region(x: i32, z: i32) -> (i32, i32) {
	return ((x as f32 / 32.0).floor() as i32, (z as f32 / 32.0).floor() as i32);
}

#[cfg(test)]
mod test {
	use super::*;
	mod chunk_to_region {
		use super::*;

		#[test]
		fn works_positive() {
			assert_eq!(chunk_to_region(6, 5), (0, 0));
		}

		#[test]
		fn works_positive_large() {
			assert_eq!(chunk_to_region(12345, 321), (385, 10));
		}

		#[test]
		fn works_zero() {
			assert_eq!(chunk_to_region(0, 0), (0, 0));
		}

		#[test]
		fn works_negative() {
			assert_eq!(chunk_to_region(-10, -20), (-1, -1));
		}

		#[test]
		fn works_negative_large() {
			assert_eq!(chunk_to_region(-1000, -2000), (-32, -63));
		}
	}
}
