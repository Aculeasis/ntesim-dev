mod config;
pub(crate) use config::validate_config;
pub(crate) mod callback;
pub(crate) mod hit;
pub(crate) mod projection;
use crate::simulation::GameFirefliesStack;

pub(crate) const BUFF_ID: &str = "fireflies.crit_damage";
const SOURCE: &str = "set:fireflies";

fn is_fireflies(buff: &ntesim_core::buffs::dispatch::ActiveBuffInstance, actor: usize) -> bool {
    use ntesim_core::buffs::dispatch::BuffRecipient;
    buff.id == BUFF_ID
        && buff.source == SOURCE
        && buff.owner_actor == actor
        && matches!(&buff.recipient, BuffRecipient::SpecificActor(index) if *index == actor)
}

pub(crate) fn stack_count(buffs: &ntesim_core::buffs::dispatch::BuffManager, actor: usize) -> u32 {
    if !buffs.may_have_id(BUFF_ID) {
        return 0;
    }
    buffs
        .instances()
        .iter()
        .filter(|buff| is_fireflies(buff, actor))
        .map(|buff| buff.stacks)
        .sum()
}

pub(crate) fn write_stacks(
    buffs: &ntesim_core::buffs::dispatch::BuffManager,
    actor: usize,
    out: &mut Vec<GameFirefliesStack>,
) -> Result<u32, String> {
    use ntesim_core::buffs::dispatch::BuffDuration;
    out.clear();
    if !buffs.may_have_id(BUFF_ID) {
        return Ok(0);
    }
    let mut count = 0;
    for buff in buffs
        .instances()
        .iter()
        .filter(|buff| is_fireflies(buff, actor))
    {
        let expires_at_us = match buff.duration {
            BuffDuration::Timed { expires_at_us, .. } => expires_at_us,
            BuffDuration::Permanent => return Err("Fireflies stacks must be timed".into()),
        };
        let value = buff
            .stat_modifiers
            .get("crit_damage_bonus")
            .copied()
            .ok_or("Fireflies stack lacks critical damage value")?;
        count += buff.stacks;
        out.push(GameFirefliesStack {
            expires_at_us,
            crit_damage_bonus: crate::simulation::ExactFraction::from_ratio(value)?,
        });
    }
    Ok(count)
}
