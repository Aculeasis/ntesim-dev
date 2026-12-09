use ntesim_content::simulation::GameEnergySource;
use ntesim_contracts::{Quality, TimeBasisPair};
use ntesim_research::trials::studio::{Observation, Sample};
use std::collections::{BTreeMap, HashMap};

const MAGIC: &[u8; 8] = b"NTEOBS3\0";
const MAX_SAMPLE_BYTES: usize = 6 * 8 + 5 * (1 + 2 * 8);

/// Encodes studio trial `Observation` slices into a compact binary framing with
/// a per-chunk interned UTF-8 string table and lossless fixed-width numbers.
pub fn encode(observations: &[Observation]) -> Result<Vec<u8>, String> {
    let mut interner = StringInterner::default();
    let mut body = Vec::with_capacity(observations.len().saturating_mul(512));
    for obs in observations {
        encode_observation(&mut body, &mut interner, obs)?;
    }

    let table_bytes: usize = interner.strings.iter().map(|s| 4 + s.len()).sum();
    let mut out = Vec::with_capacity(
        MAGIC.len() + 8 + observations.len() * MAX_SAMPLE_BYTES + table_bytes + body.len(),
    );
    out.extend_from_slice(MAGIC);
    write_usize(&mut out, observations.len())?;
    for obs in observations {
        encode_sample(&mut out, &obs.sample);
    }
    write_usize(&mut out, interner.strings.len())?;
    for s in &interner.strings {
        write_usize(&mut out, s.len())?;
        out.extend_from_slice(s.as_bytes());
    }
    out.extend_from_slice(&body);
    Ok(out)
}

/// Decodes a binary observation chunk previously encoded by [`encode`].
pub fn decode(bytes: &[u8]) -> Result<Vec<Observation>, String> {
    let mut reader = Reader::new(bytes);
    let magic = reader.read_bytes(MAGIC.len())?;
    if magic != MAGIC {
        return Err("invalid binary observation header".to_string());
    }
    let obs_count = reader.read_usize()?;
    let mut samples = Vec::with_capacity(obs_count.min(4096));
    for _ in 0..obs_count {
        samples.push(decode_sample(&mut reader)?);
    }
    let str_count = reader.read_usize()?;
    let mut strings = Vec::with_capacity(str_count.min(4096));
    for _ in 0..str_count {
        let len = reader.read_usize()?;
        let raw = reader.read_bytes(len)?;
        let text = std::str::from_utf8(raw)
            .map_err(|_| "invalid UTF-8 in binary observation string table".to_string())?;
        strings.push(text.to_string());
    }

    let mut observations = Vec::with_capacity(obs_count.min(4096));
    for sample in samples {
        observations.push(decode_observation(&mut reader, &strings, sample)?);
    }
    if !reader.is_empty() {
        return Err("trailing bytes in binary observation payload".to_string());
    }
    Ok(observations)
}

#[derive(Default)]
struct StringInterner<'a> {
    strings: Vec<&'a str>,
    indices: HashMap<&'a str, u32>,
}

impl<'a> StringInterner<'a> {
    fn intern(&mut self, value: &'a str) -> Result<u32, String> {
        if let Some(&idx) = self.indices.get(value) {
            return Ok(idx);
        }
        let idx = u32::try_from(self.strings.len())
            .map_err(|_| "binary observation string table overflow".to_string())?;
        self.strings.push(value);
        self.indices.insert(value, idx);
        Ok(idx)
    }
}

fn encode_observation<'a>(
    out: &mut Vec<u8>,
    interner: &mut StringInterner<'a>,
    obs: &'a Observation,
) -> Result<(), String> {
    out.push(encode_quality(&obs.quality));
    write_u64(out, obs.bucket_us);
    encode_values(out, interner, &obs.support)?;

    write_usize(out, obs.actors.len())?;
    for actor in &obs.actors {
        encode_values(out, interner, actor)?;
    }

    write_usize(out, obs.actions.len())?;
    for action in &obs.actions {
        encode_values(out, interner, action)?;
    }

    write_usize(out, obs.action_damage.len())?;
    for action_damage in &obs.action_damage {
        encode_values(out, interner, action_damage)?;
    }

    write_usize(out, obs.sources.len())?;
    for ((actor_idx, kind, label), (damage, hits)) in &obs.sources {
        write_usize(out, *actor_idx)?;
        write_u32(out, interner.intern(kind)?);
        write_u32(out, interner.intern(label)?);
        write_f64(out, *damage);
        write_f64(out, *hits);
    }

    write_usize(out, obs.energy.len())?;
    for ((actor_idx, source, label), (energy, effective, overflow)) in &obs.energy {
        write_usize(out, *actor_idx)?;
        out.push(encode_energy_source(*source));
        write_u32(out, interner.intern(label)?);
        write_f64(out, *energy);
        write_f64(out, *effective);
        write_f64(out, *overflow);
    }

    write_usize(out, obs.targets.len())?;
    for &target in &obs.targets {
        write_f64(out, target);
    }

    write_usize(out, obs.bins.len())?;
    for &bin in &obs.bins {
        write_u128(out, bin);
    }

    write_usize(out, obs.reactions.len())?;
    for (name, &count) in &obs.reactions {
        write_u32(out, interner.intern(name)?);
        write_u32(out, count);
    }

    write_usize(out, obs.field_times.len())?;
    for &pair in &obs.field_times {
        encode_u64_pair(out, pair);
    }
    Ok(())
}

fn decode_observation(
    reader: &mut Reader<'_>,
    strings: &[String],
    sample: Sample,
) -> Result<Observation, String> {
    let quality = decode_quality(reader.read_u8()?)?;
    let bucket_us = reader.read_u64()?;
    let support = decode_values(reader, strings)?;

    let actor_count = reader.read_usize()?;
    let mut actors = Vec::with_capacity(actor_count.min(64));
    for _ in 0..actor_count {
        actors.push(decode_values(reader, strings)?);
    }

    let action_count = reader.read_usize()?;
    let mut actions = Vec::with_capacity(action_count.min(256));
    for _ in 0..action_count {
        actions.push(decode_values(reader, strings)?);
    }

    let action_damage_count = reader.read_usize()?;
    let mut action_damage = Vec::with_capacity(action_damage_count.min(64));
    for _ in 0..action_damage_count {
        action_damage.push(decode_values(reader, strings)?);
    }

    let source_count = reader.read_usize()?;
    let mut sources = BTreeMap::new();
    for _ in 0..source_count {
        let actor_idx = reader.read_usize()?;
        let kind = read_interned(reader, strings)?;
        let label = read_interned(reader, strings)?;
        let damage = reader.read_f64()?;
        let hits = reader.read_f64()?;
        sources.insert((actor_idx, kind, label), (damage, hits));
    }

    let energy_count = reader.read_usize()?;
    let mut energy = BTreeMap::new();
    for _ in 0..energy_count {
        let actor_idx = reader.read_usize()?;
        let source = decode_energy_source(reader.read_u8()?)?;
        let label = read_interned(reader, strings)?;
        let raw = reader.read_f64()?;
        let effective = reader.read_f64()?;
        let overflow = reader.read_f64()?;
        energy.insert((actor_idx, source, label), (raw, effective, overflow));
    }

    let target_count = reader.read_usize()?;
    let mut targets = Vec::with_capacity(target_count.min(64));
    for _ in 0..target_count {
        targets.push(reader.read_f64()?);
    }

    let bin_count = reader.read_usize()?;
    let mut bins = Vec::with_capacity(bin_count.min(4096));
    for _ in 0..bin_count {
        bins.push(reader.read_u128()?);
    }

    let reaction_count = reader.read_usize()?;
    let mut reactions = BTreeMap::new();
    for _ in 0..reaction_count {
        let name = read_interned(reader, strings)?;
        let count = reader.read_u32()?;
        reactions.insert(name, count);
    }

    let field_count = reader.read_usize()?;
    let mut field_times = Vec::with_capacity(field_count.min(64));
    for _ in 0..field_count {
        field_times.push(decode_u64_pair(reader)?);
    }

    Ok(Observation {
        quality,
        bucket_us,
        sample,
        support,
        actors,
        actions,
        action_damage,
        sources,
        energy,
        targets,
        bins,
        reactions,
        field_times,
    })
}

fn encode_sample(out: &mut Vec<u8>, sample: &Sample) {
    write_u64(out, sample.seed);
    write_f64(out, sample.damage);
    encode_f64_pair(out, sample.dps);
    encode_f64_pair(out, sample.eps);
    encode_f64_pair(out, sample.granted_eps);
    encode_f64_pair(out, sample.hps);
    encode_f64_pair(out, sample.shp);
    write_u64(out, sample.relative_elapsed_us);
    write_u64(out, sample.absolute_elapsed_us);
    write_f64(out, sample.hits);
    write_f64(out, sample.events);
}

fn decode_sample(reader: &mut Reader<'_>) -> Result<Sample, String> {
    Ok(Sample {
        seed: reader.read_u64()?,
        damage: reader.read_f64()?,
        dps: decode_f64_pair(reader)?,
        eps: decode_f64_pair(reader)?,
        granted_eps: decode_f64_pair(reader)?,
        hps: decode_f64_pair(reader)?,
        shp: decode_f64_pair(reader)?,
        relative_elapsed_us: reader.read_u64()?,
        absolute_elapsed_us: reader.read_u64()?,
        hits: reader.read_f64()?,
        events: reader.read_f64()?,
    })
}

fn encode_values<'a>(
    out: &mut Vec<u8>,
    interner: &mut StringInterner<'a>,
    values: &'a BTreeMap<String, f64>,
) -> Result<(), String> {
    write_usize(out, values.len())?;
    for (key, &value) in values {
        write_u32(out, interner.intern(key)?);
        write_f64(out, value);
    }
    Ok(())
}

fn decode_values(
    reader: &mut Reader<'_>,
    strings: &[String],
) -> Result<BTreeMap<String, f64>, String> {
    let count = reader.read_usize()?;
    let mut values = BTreeMap::new();
    for _ in 0..count {
        let key = read_interned(reader, strings)?;
        let value = reader.read_f64()?;
        values.insert(key, value);
    }
    Ok(values)
}

fn encode_f64_pair(out: &mut Vec<u8>, pair: TimeBasisPair<f64>) {
    let flags = u8::from(pair.relative.is_some()) | (u8::from(pair.absolute.is_some()) << 1);
    out.push(flags);
    if let Some(relative) = pair.relative {
        write_f64(out, relative);
    }
    if let Some(absolute) = pair.absolute {
        write_f64(out, absolute);
    }
}

fn decode_f64_pair(reader: &mut Reader<'_>) -> Result<TimeBasisPair<f64>, String> {
    let flags = reader.read_u8()?;
    let relative = if (flags & 1) != 0 {
        Some(reader.read_f64()?)
    } else {
        None
    };
    let absolute = if (flags & 2) != 0 {
        Some(reader.read_f64()?)
    } else {
        None
    };
    Ok(TimeBasisPair::new(relative, absolute))
}

fn encode_u64_pair(out: &mut Vec<u8>, pair: TimeBasisPair<u64>) {
    let flags = u8::from(pair.relative.is_some()) | (u8::from(pair.absolute.is_some()) << 1);
    out.push(flags);
    if let Some(relative) = pair.relative {
        write_u64(out, relative);
    }
    if let Some(absolute) = pair.absolute {
        write_u64(out, absolute);
    }
}

fn decode_u64_pair(reader: &mut Reader<'_>) -> Result<TimeBasisPair<u64>, String> {
    let flags = reader.read_u8()?;
    let relative = if (flags & 1) != 0 {
        Some(reader.read_u64()?)
    } else {
        None
    };
    let absolute = if (flags & 2) != 0 {
        Some(reader.read_u64()?)
    } else {
        None
    };
    Ok(TimeBasisPair::new(relative, absolute))
}

fn encode_quality(quality: &Quality) -> u8 {
    match quality {
        Quality::Confirmed => 0,
        Quality::Modeled => 1,
        Quality::Research => 2,
        Quality::Incomplete => 3,
        Quality::Synthetic => 4,
    }
}

fn decode_quality(tag: u8) -> Result<Quality, String> {
    match tag {
        0 => Ok(Quality::Confirmed),
        1 => Ok(Quality::Modeled),
        2 => Ok(Quality::Research),
        3 => Ok(Quality::Incomplete),
        4 => Ok(Quality::Synthetic),
        _ => Err(format!("invalid observation quality tag: {tag}")),
    }
}

fn encode_energy_source(source: GameEnergySource) -> u8 {
    match source {
        GameEnergySource::MindRoyale => 0,
        GameEnergySource::MintHit => 2,
        GameEnergySource::SakiriHit => 3,
        GameEnergySource::ZeroHit => 4,
        GameEnergySource::IroiHit => 5,
        GameEnergySource::NanallyHit => 6,
        GameEnergySource::ChaosHit => 7,
        GameEnergySource::EdgarHit => 8,
        GameEnergySource::HotoriHit => 9,
        GameEnergySource::DaffodilHit => 10,
        GameEnergySource::BlackbirdHit => 11,
        GameEnergySource::AureliaHit => 12,
        GameEnergySource::HanielHit => 13,
        GameEnergySource::LinkoHit => 14,
        GameEnergySource::SkiaHit => 15,
        GameEnergySource::HathorHit => 16,
        GameEnergySource::HathorPower => 17,
        GameEnergySource::JiuyuanHit => 18,
        GameEnergySource::JiuyuanBudBoom => 19,
        GameEnergySource::BaicangHit => 20,
        GameEnergySource::FadiaHit => 21,
        GameEnergySource::FadiaThreshold => 22,
        GameEnergySource::ZankouHit => 23,
        GameEnergySource::ChizHit => 24,
        GameEnergySource::AdlerHit => 25,
        GameEnergySource::LacrimosaHit => 26,
        GameEnergySource::ShinkuHit => 27,
        GameEnergySource::AkaneHit => 28,
        GameEnergySource::ElymsHit => 29,
        GameEnergySource::ZeroA2 => 30,
        GameEnergySource::NanallyA1 => 31,
        GameEnergySource::SakiriA5 => 32,
        GameEnergySource::AdlerA5 => 33,
        GameEnergySource::RishiEclipse => 34,
        GameEnergySource::ReactionCharge => 35,
        GameEnergySource::HotoriTimepiece => 36,
        GameEnergySource::ExeHit => 37,
    }
}

fn decode_energy_source(tag: u8) -> Result<GameEnergySource, String> {
    match tag {
        0 => Ok(GameEnergySource::MindRoyale),
        2 => Ok(GameEnergySource::MintHit),
        3 => Ok(GameEnergySource::SakiriHit),
        4 => Ok(GameEnergySource::ZeroHit),
        5 => Ok(GameEnergySource::IroiHit),
        6 => Ok(GameEnergySource::NanallyHit),
        7 => Ok(GameEnergySource::ChaosHit),
        8 => Ok(GameEnergySource::EdgarHit),
        9 => Ok(GameEnergySource::HotoriHit),
        10 => Ok(GameEnergySource::DaffodilHit),
        11 => Ok(GameEnergySource::BlackbirdHit),
        12 => Ok(GameEnergySource::AureliaHit),
        13 => Ok(GameEnergySource::HanielHit),
        14 => Ok(GameEnergySource::LinkoHit),
        15 => Ok(GameEnergySource::SkiaHit),
        16 => Ok(GameEnergySource::HathorHit),
        17 => Ok(GameEnergySource::HathorPower),
        18 => Ok(GameEnergySource::JiuyuanHit),
        19 => Ok(GameEnergySource::JiuyuanBudBoom),
        20 => Ok(GameEnergySource::BaicangHit),
        21 => Ok(GameEnergySource::FadiaHit),
        22 => Ok(GameEnergySource::FadiaThreshold),
        23 => Ok(GameEnergySource::ZankouHit),
        24 => Ok(GameEnergySource::ChizHit),
        25 => Ok(GameEnergySource::AdlerHit),
        26 => Ok(GameEnergySource::LacrimosaHit),
        27 => Ok(GameEnergySource::ShinkuHit),
        28 => Ok(GameEnergySource::AkaneHit),
        29 => Ok(GameEnergySource::ElymsHit),
        30 => Ok(GameEnergySource::ZeroA2),
        31 => Ok(GameEnergySource::NanallyA1),
        32 => Ok(GameEnergySource::SakiriA5),
        33 => Ok(GameEnergySource::AdlerA5),
        34 => Ok(GameEnergySource::RishiEclipse),
        35 => Ok(GameEnergySource::ReactionCharge),
        36 => Ok(GameEnergySource::HotoriTimepiece),
        37 => Ok(GameEnergySource::ExeHit),
        _ => Err(format!("invalid observation energy source tag: {tag}")),
    }
}

fn read_interned(reader: &mut Reader<'_>, strings: &[String]) -> Result<String, String> {
    let idx = reader.read_u32()? as usize;
    strings
        .get(idx)
        .cloned()
        .ok_or_else(|| format!("binary observation string index {idx} out of range"))
}

fn write_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_u128(out: &mut Vec<u8>, value: u128) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn write_f64(out: &mut Vec<u8>, value: f64) {
    out.extend_from_slice(&value.to_bits().to_le_bytes());
}

fn write_usize(out: &mut Vec<u8>, value: usize) -> Result<(), String> {
    let u = u32::try_from(value)
        .map_err(|_| format!("binary observation count {value} exceeds u32"))?;
    write_u32(out, u);
    Ok(())
}

struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], String> {
        if self.bytes.len() < len {
            return Err("unexpected end of binary observation payload".to_string());
        }
        let (head, tail) = self.bytes.split_at(len);
        self.bytes = tail;
        Ok(head)
    }

    fn read_u8(&mut self) -> Result<u8, String> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_u32(&mut self) -> Result<u32, String> {
        let raw: [u8; 4] = self
            .read_bytes(4)?
            .try_into()
            .map_err(|_| "short u32".to_string())?;
        Ok(u32::from_le_bytes(raw))
    }

    fn read_u64(&mut self) -> Result<u64, String> {
        let raw: [u8; 8] = self
            .read_bytes(8)?
            .try_into()
            .map_err(|_| "short u64".to_string())?;
        Ok(u64::from_le_bytes(raw))
    }

    fn read_u128(&mut self) -> Result<u128, String> {
        let raw: [u8; 16] = self
            .read_bytes(16)?
            .try_into()
            .map_err(|_| "short u128".to_string())?;
        Ok(u128::from_le_bytes(raw))
    }

    fn read_f64(&mut self) -> Result<f64, String> {
        Ok(f64::from_bits(self.read_u64()?))
    }

    fn read_usize(&mut self) -> Result<usize, String> {
        Ok(self.read_u32()? as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn roundtrip_empty_observations() {
        let bytes = encode(&[]).expect("encode empty");
        assert!(decode(&bytes).expect("decode empty").is_empty());
    }

    #[test]
    fn roundtrip_full_observations_preserves_variants_and_u128_bins() {
        assert!(decode_energy_source(1).is_err());
        let all_sources = (0u8..=37)
            .filter(|&tag| tag != 1)
            .map(|tag| {
                let src = decode_energy_source(tag).expect("valid tag");
                (
                    (usize::from(tag), src, format!("kind_{}", tag % 3)),
                    (1.5, 2.25, 0.5),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let observations = vec![
            Observation {
                quality: Quality::Confirmed,
                bucket_us: 1_000_000,
                sample: Sample {
                    seed: 42,
                    damage: 123_456.75,
                    dps: TimeBasisPair::new(Some(1000.5), Some(950.25)),
                    eps: TimeBasisPair::new(Some(12.5), None),
                    granted_eps: TimeBasisPair::new(None, Some(4.0)),
                    hps: TimeBasisPair::new(None, None),
                    shp: TimeBasisPair::new(Some(0.0), Some(1.25)),
                    relative_elapsed_us: 12_345_678,
                    absolute_elapsed_us: 13_000_000,
                    hits: 89.0,
                    events: 140.0,
                },
                support: BTreeMap::from([("gross_healing".to_string(), 10.5)]),
                actors: vec![BTreeMap::from([("dps".to_string(), 1000.5)])],
                actions: vec![BTreeMap::from([("skill".to_string(), 42.0)])],
                action_damage: vec![BTreeMap::from([("qte".to_string(), 999.5)])],
                sources: BTreeMap::from([(
                    (0, "skill".to_string(), "scorch".to_string()),
                    (999.5, 12.0),
                )]),
                energy: all_sources,
                targets: vec![123_456.75, 0.0],
                bins: vec![
                    0,
                    1,
                    (1u128 << 53) + 7,
                    u128::from(u64::MAX) + 12345,
                    u128::MAX,
                ],
                reactions: BTreeMap::from([("scorched".to_string(), 7)]),
                field_times: vec![
                    TimeBasisPair::new(Some(5_000_000), Some(5_500_000)),
                    TimeBasisPair::new(None, None),
                ],
            },
            Observation {
                quality: Quality::Synthetic,
                bucket_us: 500_000,
                sample: Sample {
                    seed: 43,
                    damage: 0.0,
                    dps: TimeBasisPair::default(),
                    eps: TimeBasisPair::default(),
                    granted_eps: TimeBasisPair::default(),
                    hps: TimeBasisPair::default(),
                    shp: TimeBasisPair::default(),
                    relative_elapsed_us: 0,
                    absolute_elapsed_us: 0,
                    hits: 0.0,
                    events: 0.0,
                },
                support: BTreeMap::new(),
                actors: vec![],
                actions: vec![],
                action_damage: vec![],
                sources: BTreeMap::new(),
                energy: BTreeMap::new(),
                targets: vec![],
                bins: vec![],
                reactions: BTreeMap::new(),
                field_times: vec![],
            },
        ];

        let encoded = encode(&observations).expect("encode");
        let decoded = decode(&encoded).expect("decode");
        assert_eq!(decoded.len(), observations.len());
        assert_eq!(decoded[0].quality, Quality::Confirmed);
        assert_eq!(decoded[1].quality, Quality::Synthetic);
        assert_eq!(decoded[0].bins, observations[0].bins);
        assert_eq!(decoded[0].energy, observations[0].energy);
        assert_eq!(decoded[0].sources, observations[0].sources);
        assert_eq!(decoded[0].action_damage, observations[0].action_damage);
        assert_eq!(decoded[0].field_times, observations[0].field_times);
        assert_eq!(decoded[0].sample.seed, 42);
        assert_eq!(decoded[0].sample.dps, observations[0].sample.dps);
        assert_eq!(decoded[0].sample.eps, observations[0].sample.eps);
        assert_eq!(
            decoded[0].sample.granted_eps,
            observations[0].sample.granted_eps
        );
    }

    #[test]
    fn reject_corrupt_or_truncated_payloads() {
        let valid = encode(&[]).expect("encode");
        assert!(decode(&valid[..valid.len() - 1]).is_err());
        let mut bad_magic = valid.clone();
        bad_magic[0] = b'X';
        assert!(decode(&bad_magic).is_err());
        let mut trailing = valid;
        trailing.push(0);
        assert!(decode(&trailing).is_err());
    }
}
