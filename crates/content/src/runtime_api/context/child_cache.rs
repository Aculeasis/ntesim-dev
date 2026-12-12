use super::*;
use std::hash::BuildHasher;
use std::sync::{LazyLock, RwLock};

type ChildPacketCoordinates<'a> = (&'a str, &'a str, &'a str, &'a str, u32);

struct ChildPacketCacheKey {
    content_id: String,
    character_id: String,
    ability_id: String,
    damage_effect_id: String,
    array_index: u32,
}

impl ChildPacketCacheKey {
    fn coordinates(&self) -> ChildPacketCoordinates<'_> {
        (
            &self.content_id,
            &self.character_id,
            &self.ability_id,
            &self.damage_effect_id,
            self.array_index,
        )
    }
}

pub(super) struct ChildPacketCacheEntry {
    pub(super) base_atk_rate: ntesim_core::formula::Ratio,
    pub(super) scaling_stat: crate::simulation::NativeScalingStat,
    pub(super) packet: Arc<crate::simulation::metadata::PacketMetadata>,
    pub(super) binding: crate::simulation::metadata::ActionPacketBinding,
}

pub(super) type CachedChild = Result<Arc<ChildPacketCacheEntry>, String>;

#[derive(Default)]
struct ChildPackets {
    candidates:
        ntesim_core::FastHashMap<u64, Vec<(ChildPacketCacheKey, Arc<ChildPacketCacheEntry>)>>,
    count: usize,
}

impl ChildPackets {
    fn get(
        &self,
        hash: u64,
        coordinates: ChildPacketCoordinates<'_>,
    ) -> Option<&Arc<ChildPacketCacheEntry>> {
        self.candidates
            .get(&hash)?
            .iter()
            .find_map(|(key, value)| (key.coordinates() == coordinates).then_some(value))
    }
}

static CHILD_PACKET_CACHE: LazyLock<RwLock<ChildPackets>> = LazyLock::new(RwLock::default);
const MAX_CACHED_CHILD_PACKETS: usize = 4_096;

pub(super) fn resolve_child_packet(
    content_id: &str,
    character_id: &str,
    action_metadata: &Arc<crate::simulation::metadata::ActionMetadata>,
    damage_effect_id: &str,
    array_index: u32,
) -> CachedChild {
    let coordinates = (
        content_id,
        character_id,
        action_metadata.ability_id.as_str(),
        damage_effect_id,
        array_index,
    );
    let hash = ntesim_core::fast_hash::FxBuildHasher.hash_one(coordinates);

    if let Some(res) = CHILD_PACKET_CACHE
        .read()
        .ok()
        .and_then(|cache| cache.get(hash, coordinates).cloned())
    {
        return Ok(res);
    }

    let compute = || -> Result<ChildPacketCacheEntry, String> {
        let tables = ntesim_data::skill_levels::frozen::tables();
        let coeff = crate::build::resolve_native_packet_coefficient(
            tables,
            &crate::build::PacketCoefficientRequest {
                content_id,
                character_id,
                ability_id: &action_metadata.ability_id,
                damage_effect_id,
                array_index,
                research_metadata: None,
            },
        )?;
        let base_atk_rate = coeff.rate;
        let scaling_stat = coeff.scaling_stat;

        let packet_meta = crate::simulation::metadata::resolve_packet_for_action(
            content_id,
            tables,
            character_id,
            action_metadata,
            damage_effect_id,
        )?;

        Ok(ChildPacketCacheEntry {
            base_atk_rate,
            scaling_stat,
            packet: packet_meta.packet,
            binding: packet_meta.binding,
        })
    };

    let entry = Arc::new(compute()?);
    if let Ok(mut cache) = CHILD_PACKET_CACHE.write() {
        if let Some(existing) = cache.get(hash, coordinates) {
            return Ok(existing.clone());
        }
        if cache.count < MAX_CACHED_CHILD_PACKETS {
            let key = ChildPacketCacheKey {
                content_id: content_id.to_owned(),
                character_id: character_id.to_owned(),
                ability_id: action_metadata.ability_id.clone(),
                damage_effect_id: damage_effect_id.to_owned(),
                array_index,
            };
            cache
                .candidates
                .entry(hash)
                .or_default()
                .push((key, entry.clone()));
            cache.count += 1;
        }
    }
    Ok(entry)
}
