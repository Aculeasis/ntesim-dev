use ntesim_content::simulation::{
    ActorWarning, CritOvercap, ExactFraction, GameEnergySource, RotationWarning,
    RotationWarningKind,
};
use ntesim_contracts::{Quality, TimeBasisPair};
use ntesim_research::trials::studio::{CritObservation, Observation, Sample, Values};
use std::collections::BTreeMap;
use std::sync::Arc;

const MAGIC: &[u8; 8] = b"NTEOBS7\0";
const WARNING_KINDS: &[RotationWarningKind] = {
    use RotationWarningKind::*;
    &[
        SkillCooldown,
        UltimateCooldown,
        SwapCooldown,
        DodgeCooldown,
        InsufficientEnergy,
        InsufficientStamina,
        InsufficientResources,
        SkillUnavailable,
        SwapRestricted,
        RedundantSwap,
        InputRecovery,
    ]
};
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

struct InternedName {
    text: Arc<str>,
    metric: Option<&'static str>,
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
        // Resolve fixed metric names once per chunk. Source and energy keys share the Arc.
        strings.push(InternedName {
            text: Arc::from(text),
            metric: Observation::metric_name(text),
        });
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
    indices: ntesim_core::FastHashMap<&'a str, u32>,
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
        out.push(encode_energy_source(source));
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

    write_usize(out, obs.crit_overcap.len())?;
    for slot in &obs.crit_overcap {
        write_u128(out, slot.actor_damage);
        let stats = &slot.stats;
        write_u64(out, stats.eligible_hits);
        write_u64(out, stats.over_hits);
        if stats.over_hits > 0 {
            write_u128(out, stats.over_damage);
            for excess in [stats.min_excess, stats.max_excess, stats.total_excess] {
                write_u128(out, excess.numerator);
                write_u128(out, excess.denominator);
            }
        }
    }
    write_usize(out, obs.rotation_warnings.len())?;
    for warning in &obs.rotation_warnings {
        let kind = WARNING_KINDS
            .iter()
            .position(|k| *k == warning.category)
            .ok_or("Unknown rotation warning type")?;
        out.push(kind as u8);
        write_usize(out, warning.actors.len())?;
        for actor in &warning.actors {
            write_usize(out, actor.actor_index)?;
            write_u64(out, actor.wait_us);
            write_u64(out, actor.skipped);
            write_u32(out, interner.intern(&actor.example)?);
            out.push(u8::from(actor.more_lines));
            write_usize(out, actor.lines.len())?;
            for &line in &actor.lines {
                write_usize(out, line)?;
            }
        }
    }
    write_usize(out, obs.field_times.len())?;
    for &pair in &obs.field_times {
        encode_pair(out, pair, write_u64);
    }
    Ok(())
}

fn decode_observation(
    reader: &mut Reader<'_>,
    strings: &[InternedName],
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
    // The encoder emits keys in order. Collect in bulk so sorted runs
    // can build tree nodes directly, retaining last-write wins for duplicates.
    let sources = (0..source_count)
        .map(|_| {
            let key = (
                reader.read_usize()?,
                read_interned(reader, strings)?.text.clone(),
                read_interned(reader, strings)?.text.clone(),
            );
            Ok((key, (reader.read_f64()?, reader.read_f64()?)))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;

    let energy_count = reader.read_usize()?;
    let energy = (0..energy_count)
        .map(|_| {
            let key = (
                reader.read_usize()?,
                decode_energy_source(reader.read_u8()?)?,
                read_interned(reader, strings)?.text.clone(),
            );
            Ok((
                key,
                (reader.read_f64()?, reader.read_f64()?, reader.read_f64()?),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;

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
        let name = read_interned(reader, strings)?.text.to_string();
        let count = reader.read_u32()?;
        reactions.insert(name, count);
    }

    let mut crit_overcap = Vec::new();
    let slots = reader.read_usize()?;
    if slots != 0 && slots != actors.len() {
        return Err("Invalid CRIT slot count".into());
    }
    for _ in 0..slots {
        let actor_damage = reader.read_u128()?;
        let mut stats = CritOvercap {
            eligible_hits: reader.read_u64()?,
            over_hits: reader.read_u64()?,
            ..Default::default()
        };
        if stats.over_hits > 0 {
            stats.over_damage = reader.read_u128()?;
            for excess in [
                &mut stats.min_excess,
                &mut stats.max_excess,
                &mut stats.total_excess,
            ] {
                *excess = ExactFraction::new(reader.read_u128()?, reader.read_u128()?)?;
            }
        }
        crit_overcap.push(CritObservation {
            actor_damage,
            stats,
        });
    }
    let mut rotation_warnings = Vec::new();
    for _ in 0..reader.read_usize()? {
        let category = *WARNING_KINDS
            .get(usize::from(reader.read_u8()?))
            .ok_or("Invalid rotation warning type")?;
        let mut actors = Vec::new();
        for _ in 0..reader.read_usize()? {
            let actor_index = reader.read_usize()?;
            let wait_us = reader.read_u64()?;
            let skipped = reader.read_u64()?;
            let example = read_interned(reader, strings)?.text.to_string();
            let more_lines = reader.read_u8()? != 0;
            let mut lines = Vec::new();
            for _ in 0..reader.read_usize()? {
                lines.push(reader.read_usize()?);
            }
            actors.push(ActorWarning {
                actor_index,
                wait_us,
                skipped,
                example,
                more_lines,
                lines,
                affected_trials: 1,
            });
        }
        rotation_warnings.push(RotationWarning {
            category,
            actors,
            affected_trials: 1,
        });
    }
    let field_count = reader.read_usize()?;
    let mut field_times = Vec::with_capacity(field_count.min(64));
    for _ in 0..field_count {
        field_times.push(decode_pair(reader, Reader::read_u64)?);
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
        crit_overcap,
        rotation_warnings,
        field_times,
    })
}

fn encode_sample(out: &mut Vec<u8>, sample: &Sample) {
    write_u64(out, sample.seed);
    write_f64(out, sample.damage);
    encode_pair(out, sample.dps, write_f64);
    encode_pair(out, sample.eps, write_f64);
    encode_pair(out, sample.granted_eps, write_f64);
    encode_pair(out, sample.hps, write_f64);
    encode_pair(out, sample.shp, write_f64);
    write_u64(out, sample.relative_elapsed_us);
    write_u64(out, sample.absolute_elapsed_us);
    write_f64(out, sample.hits);
    write_f64(out, sample.events);
}

fn decode_sample(reader: &mut Reader<'_>) -> Result<Sample, String> {
    Ok(Sample {
        seed: reader.read_u64()?,
        damage: reader.read_f64()?,
        dps: decode_pair(reader, Reader::read_f64)?,
        eps: decode_pair(reader, Reader::read_f64)?,
        granted_eps: decode_pair(reader, Reader::read_f64)?,
        hps: decode_pair(reader, Reader::read_f64)?,
        shp: decode_pair(reader, Reader::read_f64)?,
        relative_elapsed_us: reader.read_u64()?,
        absolute_elapsed_us: reader.read_u64()?,
        hits: reader.read_f64()?,
        events: reader.read_f64()?,
    })
}

fn encode_values<'a>(
    out: &mut Vec<u8>,
    interner: &mut StringInterner<'a>,
    values: &'a Values,
) -> Result<(), String> {
    write_usize(out, values.len())?;
    for (key, &value) in values {
        write_u32(out, interner.intern(key)?);
        write_f64(out, value);
    }
    Ok(())
}

fn decode_values(reader: &mut Reader<'_>, strings: &[InternedName]) -> Result<Values, String> {
    let count = reader.read_usize()?;
    let mut values = BTreeMap::new();
    for _ in 0..count {
        let name = read_interned(reader, strings)?;
        let key = match name.metric {
            Some(key) => key.into(),
            None => name.text.to_string().into(),
        };
        values.insert(key, reader.read_f64()?);
    }
    Ok(values)
}

fn encode_pair<T>(out: &mut Vec<u8>, pair: TimeBasisPair<T>, write: fn(&mut Vec<u8>, T)) {
    out.push(u8::from(pair.relative.is_some()) | (u8::from(pair.absolute.is_some()) << 1));
    for value in [pair.relative, pair.absolute].into_iter().flatten() {
        write(out, value);
    }
}

fn decode_pair<'a, T>(
    reader: &mut Reader<'a>,
    read: fn(&mut Reader<'a>) -> Result<T, String>,
) -> Result<TimeBasisPair<T>, String> {
    let flags = reader.read_u8()?;
    if flags > 0b11 {
        return Err("invalid binary observation time basis flags".into());
    }
    Ok(TimeBasisPair::new(
        (flags & 1 != 0).then(|| read(reader)).transpose()?,
        (flags & 2 != 0).then(|| read(reader)).transpose()?,
    ))
}

// Pin both directions to explicit protocol tags. Enum declaration order is irrelevant.
macro_rules! observation_tags {
    ($ty:ident, $encode:ident, $decode:ident, $label:literal, { $($variant:ident = $tag:literal),+ $(,)? }) => {
        fn $encode(value: &$ty) -> u8 {
            match value { $($ty::$variant => $tag,)+ }
        }

        #[deny(unreachable_patterns)]
        fn $decode(tag: u8) -> Result<$ty, String> {
            match tag {
                $($tag => Ok($ty::$variant),)+
                _ => Err(format!("invalid observation {} tag: {tag}", $label)),
            }
        }
    };
}

observation_tags!(Quality, encode_quality, decode_quality, "quality", {
    Confirmed = 0,
    Modeled = 1,
    Research = 2,
    Incomplete = 3,
    Synthetic = 4,
});

observation_tags!(GameEnergySource, encode_energy_source, decode_energy_source, "energy source", {
    MindRoyale = 0,
    MintHit = 2,
    SakiriHit = 3,
    ZeroHit = 4,
    IroiHit = 5,
    NanallyHit = 6,
    ChaosHit = 7,
    EdgarHit = 8,
    HotoriHit = 9,
    DaffodilHit = 10,
    BlackbirdHit = 11,
    AureliaHit = 12,
    HanielHit = 13,
    LinkoHit = 14,
    SkiaHit = 15,
    HathorHit = 16,
    HathorPower = 17,
    JiuyuanHit = 18,
    JiuyuanBudBoom = 19,
    BaicangHit = 20,
    FadiaHit = 21,
    FadiaThreshold = 22,
    ZankouHit = 23,
    ChizHit = 24,
    AdlerHit = 25,
    LacrimosaHit = 26,
    ShinkuHit = 27,
    AkaneHit = 28,
    ElymsHit = 29,
    ZeroA2 = 30,
    NanallyA1 = 31,
    SakiriA5 = 32,
    AdlerA5 = 33,
    RishiEclipse = 34,
    ReactionCharge = 35,
    HotoriTimepiece = 36,
    ExeHit = 37,
    NitsaHit = 38,
});

fn read_interned<'a>(
    reader: &mut Reader<'_>,
    strings: &'a [InternedName],
) -> Result<&'a InternedName, String> {
    let idx = reader.read_u32()? as usize;
    strings
        .get(idx)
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
        assert_eq!(decode_energy_source(2).unwrap(), GameEnergySource::MintHit);
        assert_eq!(encode_energy_source(&GameEnergySource::HotoriTimepiece), 36);
        assert_eq!(encode_energy_source(&GameEnergySource::ExeHit), 37);
        assert_eq!(encode_energy_source(&GameEnergySource::NitsaHit), 38);
        assert_eq!(decode_quality(3).unwrap(), Quality::Incomplete);
        let all_sources = (0u8..=38)
            .filter(|&tag| tag != 1)
            .map(|tag| {
                let src = decode_energy_source(tag).expect("valid tag");
                (
                    (usize::from(tag), src, format!("kind_{}", tag % 3).into()),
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
                support: BTreeMap::from([("gross_healing".into(), 10.5)]),
                actors: vec![BTreeMap::from([
                    ("dps".into(), 1000.5),
                    ("mental_damage".into(), 250.),
                ])],
                actions: vec![BTreeMap::from([("skill".into(), 42.0)])],
                action_damage: vec![BTreeMap::from([("qte".into(), 999.5)])],
                sources: BTreeMap::from([((0, "skill".into(), "scorch".into()), (999.5, 12.0))]),
                energy: all_sources,
                targets: vec![123_456.75, 0.0],
                bins: vec![
                    0,
                    1,
                    (1u128 << 53) + 7,
                    u128::from(u64::MAX) + 12345,
                    u128::MAX,
                ],
                crit_overcap: vec![CritObservation {
                    actor_damage: u128::from(u64::MAX) + 1,
                    stats: CritOvercap {
                        eligible_hits: 3,
                        over_hits: 2,
                        over_damage: 321,
                        min_excess: ExactFraction::new(1, 20).unwrap(),
                        max_excess: ExactFraction::new(1, 10).unwrap(),
                        total_excess: ExactFraction::new(3, 20).unwrap(),
                    },
                }],
                rotation_warnings: vec![ntesim_content::simulation::RotationWarning {
                    category: ntesim_content::simulation::RotationWarningKind::InsufficientEnergy,
                    affected_trials: 1,
                    actors: vec![ntesim_content::simulation::ActorWarning {
                        actor_index: 0,
                        affected_trials: 1,
                        skipped: 2,
                        wait_us: 0,
                        lines: vec![2, 3],
                        more_lines: false,
                        example: "Missing energy".into(),
                    }],
                }],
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
                crit_overcap: vec![],
                rotation_warnings: Vec::new(),
                reactions: BTreeMap::new(),
                field_times: vec![],
            },
        ];

        let encoded = encode(&observations).expect("encode");
        let decoded = decode(&encoded).expect("decode");
        assert_eq!(decoded.len(), observations.len());
        assert_eq!(decoded[0].crit_overcap, observations[0].crit_overcap);
        assert_eq!(
            decoded[0].rotation_warnings,
            observations[0].rotation_warnings
        );
        assert_eq!(decoded[0].quality, Quality::Confirmed);
        assert_eq!(decoded[1].quality, Quality::Synthetic);
        assert_eq!(decoded[0].bins, observations[0].bins);
        assert_eq!(decoded[0].energy, observations[0].energy);
        assert_eq!(decoded[0].sources, observations[0].sources);
        assert_eq!(decoded[0].actors, observations[0].actors);
        assert!(matches!(
            decoded[0].actors[0]
                .get_key_value("mental_damage")
                .unwrap()
                .0,
            std::borrow::Cow::Borrowed(_)
        ));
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
        // Supply both values so truncation cannot mask an invalid flag byte.
        let mut pair = [0; 17];
        for flags in 0..=u8::MAX {
            pair[0] = flags;
            let result = decode_pair(&mut Reader::new(&pair), Reader::read_u64);
            assert_eq!(result.is_ok(), flags <= 3, "flags {flags:#04x}");
        }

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
