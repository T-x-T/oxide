use super::*;

use crate::packets::*;

#[derive(Debug, PartialEq, Clone)]
pub struct EnderDragon {
	pub common: CommonEntity,
	pub mob: CommonMob,
}

impl CommonEntityTrait for EnderDragon {
	fn new(data: CommonEntity, extra_nbt: NbtListTag) -> Self {
		let mob = if extra_nbt.as_tag_compound().is_empty() {
			CommonMob { health: 400.0, ..Default::default() }
		} else {
			CommonMob::from_nbt(extra_nbt.clone())
		};

		return Self { common: data, mob };
	}

	fn is_mob(&self) -> bool {
		return true;
	}

	fn get_mob_data(&self) -> &CommonMob {
		return &self.mob;
	}

	fn get_mob_data_mut(&mut self) -> &mut CommonMob {
		return &mut self.mob;
	}

	fn set_mob_data(&mut self, common_mob_data: CommonMob) {
		self.mob = common_mob_data;
	}

	fn to_nbt_extras(&self) -> Vec<NbtTag> {
		return self.mob.to_nbt();
	}

	fn get_type(&self) -> i32 {
		return data::entities::get_id_from_name("minecraft:ender_dragon");
	}

	fn get_metadata(&self) -> Vec<EntityMetadata> {
		return Vec::new();
	}

	fn get_common_entity_data(&self) -> &CommonEntity {
		return &self.common;
	}

	fn get_common_entity_data_mut(&mut self) -> &mut CommonEntity {
		return &mut self.common;
	}

	fn set_common_entity_data(&mut self, common_entity_data: CommonEntity) {
		self.common = common_entity_data;
	}

	//(height, width) https://minecraft.wiki/w/Hitbox
	fn get_hitbox(&self) -> (f64, f64) {
		return (8.0, 16.0);
	}

	fn get_eye_height(&self) -> f64 {
		return 6.8;
	}

	fn get_mob_type(&self) -> MobType {
		return MobType::Monster;
	}

	fn get_default_ai_behavior(&self) -> AiBehavior {
		AiBehavior::EnderDragon
	}

	fn extra_tick(
		&mut self,
		dimension: &Dimension,
		players: &[Player],
		packet_sender: &PacketSender,
		_entity_id_manager: &EntityIdManager,
		_block_state_data: &HashMap<String, basic_types::blocks::Block>,
	) -> Vec<EntityTickOutcome> {
		//Healing
		if self.get_mob_data().health <= 399.9 {
			let mut end_crystal_distances: Vec<(&Entity, f64)> = dimension
				.entities
				.iter()
				.filter(|x| x.get_type_string() == "minecraft:end_crystal")
				.map(|x| (x, x.get_common_entity_data().position.distance_to(self.get_common_entity_data().position)))
				.collect();
			end_crystal_distances.sort_by(|a, b| a.1.total_cmp(&b.1));
			if end_crystal_distances.first().is_some_and(|x| x.1 <= 32.0) {
				self.get_mob_data_mut().health += 0.1;
			}
		}

		//Update bossbar health
		//TODO: dont send this every tick
		packet_sender.send_packet_to_everyone(
			players,
			crate::packets::clientbound::play::BossBar::PACKET_ID,
			crate::packets::clientbound::play::BossBar {
				uuid: 0,
				action: crate::packets::clientbound::play::BossBarAction::UpdateHealth { health: self.get_mob_data().health / 400.0 },
			},
		);

		return Vec::new();
	}
}
