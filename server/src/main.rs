#![allow(clippy::needless_return)]
#![allow(clippy::needless_range_loop)]

use base64::Engine;
use dashmap::{DashMap, DashSet};
use lib::packets::Packet;
use lib::types::*;
use std::error::Error;
use std::fs;
use std::io::{BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

mod command;
mod packet_handlers;
mod terminal_input;
mod tickloop;

fn main() {
	println!("Starting the oxide server");
	initialize_server();
}

fn initialize_server() {
	let listener = TcpListener::bind(std::env::var("OXIDE_LISTEN_ON").unwrap_or("0.0.0.0:25565".to_string())).unwrap();
	println!("oxide listening on {}", listener.local_addr().unwrap());

	let icon_path = PathBuf::from(std::env::var("OXIDE_WORLD_PATH").unwrap_or_else(|_| "./world".to_string())).join("icon.png");

	let icon_base64 = fs::read(icon_path).map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes)).unwrap_or_default();

	let block_states = data::blocks::get_blocks();
	let loot_tables = data::loot_tables::get_loot_tables();
	let recipes = data::recipes::get_recipes();

	let world_loader =
		lib::world::loader::vanilla::Loader { path: Path::new(&std::env::var("OXIDE_WORLD_PATH").unwrap_or("./world".to_string())).to_owned() };

	let default_gamemode = match std::env::var("OXIDE_DEFAULT_GAMEMODE").unwrap_or("survival".to_string()).as_str() {
		"survival" => Gamemode::Survival,
		"creative" => Gamemode::Creative,
		"adventure" => Gamemode::Adventure,
		"spectator" => Gamemode::Spectator,
		_ => Gamemode::Survival,
	};

	let entity_id_manager = EntityIdManager::default();
	let mut game = Game {
		players: Mutex::new(Vec::new()),
		world: Mutex::new(World::new(world_loader, &entity_id_manager, &block_states)),
		entity_id_manager,
		icon_base64,
		commands: Mutex::new(Vec::new()),
		last_save_all_timestamp: Mutex::new(std::time::Instant::now()),
		last_player_keepalive_timestamp: Mutex::new(std::time::Instant::now()),
		block_state_data: block_states,
		connections: DashMap::new(),
		packet_handler_actions: Mutex::new(Vec::new()),
		packet_sender: PacketSender { packet_send_queues: DashMap::new() },
		default_gamemode,
		loot_tables,
		recipe_manager: RecipeManager::new(recipes),
		task_queue: DashSet::new(),
	};

	command::init(&mut game);

	let game: Arc<Game> = Arc::new(game);

	terminal_input::init(game.clone());

	let mut world = game.world.lock().unwrap();
	let mut dimensions = std::mem::take(&mut world.dimensions);
	for (dimension_name, dimension) in &mut dimensions {
		let receiver = dimension.get_chunk_loading_receiver();
		let game_clone = game.clone();
		let dimension_name_clone = dimension_name.clone();
		std::thread::spawn(move || {
			let game = game_clone.clone();
			for (chunk_x, chunk_z) in receiver.iter() {
				//TODO: we should be able to load data from disk without locking the world, but thats just my two cents
				let mut world = game.world.lock().unwrap();
				if world.dimensions.get(&dimension_name_clone).unwrap().chunks.contains_key(&(chunk_x, chunk_z)) {
					continue;
				}
				let chunk = world.loader.load_chunk(chunk_x, chunk_z, &game.block_state_data, &dimension_name_clone);
				let mut entities = world.loader.load_entities_in_chunk(chunk_x, chunk_z, &game.entity_id_manager, &dimension_name_clone);
				let dimension = world.dimensions.get_mut(&dimension_name_clone).unwrap();
				dimension.chunks.insert((chunk_x, chunk_z), chunk);
				dimension.entities.append(&mut entities);
			}
		});
	}
	world.dimensions = dimensions;
	drop(world);

	let game_clone = game.clone();
	std::thread::spawn(move || main_loop(game_clone));

	for stream in listener.incoming() {
		let stream = stream.unwrap();

		game.connections.entry(stream.peer_addr().unwrap()).or_insert(Connection {
			state: lib::ConnectionState::Handshaking,
			player_name: None,
			player_uuid: None,
		});

		//RX
		println!("New Connection from {}", stream.peer_addr().unwrap());
		let game_clone = game.clone();
		let stream_clone = stream.try_clone().unwrap();
		std::thread::spawn(move || {
			let mut stream = stream_clone;
			let peer_addr = stream.peer_addr().unwrap();
			let mut buf_reader = BufReader::new(stream.try_clone().unwrap());
			let game = game_clone.clone();
			loop {
				let Ok(packet) = lib::utils::read_packet(&mut buf_reader) else {
					println!("client disconnected");
					disconnect_player(&peer_addr, game.clone());
					break;
				};

				let packet_handler_result = packet_handlers::handle_packet(packet, &mut stream, game.clone());
				if packet_handler_result.is_err() {
					println!("got error, so lets disconnect: {}", packet_handler_result.err().unwrap());
					disconnect_player(&peer_addr, game);
					break;
				}
				if let Ok(packet_handler_result) = packet_handler_result
					&& let Some(packet_handler_result) = packet_handler_result
				{
					game.packet_handler_actions.lock().unwrap().push(packet_handler_result);
				}

				std::thread::sleep(std::time::Duration::from_millis(1));
			}
		});

		//TX
		let game_clone = game.clone();
		std::thread::spawn(move || {
			let stream = stream.try_clone().unwrap();
			let game = game_clone.clone();
			let Ok(peer_addr) = stream.peer_addr() else {
				return;
			};

			let (tx, rx) = channel();
			game.packet_sender.packet_send_queues.insert(peer_addr, tx);

			for (packet_id, packet_data) in rx.iter() {
				if send_packet(&stream, packet_id, packet_data).is_err() {
					return;
				}
			}
		});
	}
}

//copy of this function exists in proxy too
fn send_packet(mut stream: &TcpStream, packet_id: u8, mut data: Vec<u8>) -> Result<(), Box<dyn Error>> {
	let mut serialized_id: Vec<u8> = lib::serialize::varint(packet_id as i32);
	let mut packet: Vec<u8> = lib::serialize::varint((data.len() + serialized_id.len()) as i32);
	packet.append(&mut serialized_id);
	packet.append(&mut data);

	stream.write_all(packet.as_slice())?;
	stream.flush()?;

	return Ok(());
}

fn disconnect_player(peer_addr: &SocketAddr, game: Arc<Game>) {
	let mut players = game.players.lock().unwrap();
	let player_to_remove = players.iter().find(|x| x.peer_socket_address == *peer_addr);
	if let Some(player_to_remove) = player_to_remove {
		player_to_remove.save_to_disk();

		game.packet_sender.send_packet_to_everyone(
			&players,
			lib::packets::clientbound::play::PlayerInfoRemove::PACKET_ID,
			lib::packets::clientbound::play::PlayerInfoRemove { uuids: vec![player_to_remove.get_common_entity_data().uuid] },
		);
		game.packet_sender.send_packet_to_everyone(
			&players,
			lib::packets::clientbound::play::RemoveEntities::PACKET_ID,
			lib::packets::clientbound::play::RemoveEntities { entity_ids: vec![player_to_remove.get_common_entity_data().entity_id] },
		);

		game.packet_sender.send_packet_to_everyone(
			&players,
			lib::packets::clientbound::play::SystemChatMessage::PACKET_ID,
			lib::packets::clientbound::play::SystemChatMessage {
				content: NbtTag::Root(vec![
					NbtTag::String("type".to_string(), "text".to_string()),
					NbtTag::String("text".to_string(), format!("{} left the game", player_to_remove.display_name)),
				]),
				overlay: false,
			},
		);
	}

	game.connections.remove(peer_addr);

	game.packet_sender.packet_send_queues.remove(peer_addr);
	players.retain(|x| x.peer_socket_address != *peer_addr);
}

fn main_loop(game: Arc<Game>) {
	loop {
		let start_time = std::time::Instant::now();

		let tick_timings = tickloop::tick(game.clone());

		let end_time = std::time::Instant::now();
		let tick_duration = end_time - start_time;

		if std::time::Duration::from_millis(50) > tick_duration {
			std::thread::sleep(std::time::Duration::from_millis(50) - tick_duration);
		} else {
			println!("tick took longer than 50ms! It finished in {tick_duration:.2?}\n{tick_timings:?}");
		}
	}
}
