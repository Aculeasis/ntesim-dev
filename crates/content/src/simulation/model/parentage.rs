use super::{GameScenarioReport, GameSwitchOrigin};

impl GameScenarioReport {
    /// Validate concrete damage-parent links without inferring a missing cast.
    pub fn validate_damage_parentage(&self) -> Result<(), String> {
        for index in 0..self.hit_receipts.len() {
            if self.hit_metadata(&self.hit_receipts[index]).is_none() {
                return Err("Hit receipt has no catalog entry.".into());
            }
            validate_hit_parent(&self.hit_receipts, index, |hit| HitParentage {
                parent_hit_index: hit.parent_hit_index,
                time_us: hit.time_us,
                actor_index: hit.actor_index,
                target_index: hit.target_index,
                command_index: hit.command_index,
                autonomous_event_index: hit.autonomous_event_index,
                switch_origin: &hit.switch_origin,
            })?;
        }
        Ok(())
    }
}

pub(crate) struct HitParentage<'a> {
    pub parent_hit_index: Option<usize>,
    pub time_us: u64,
    pub actor_index: usize,
    pub target_index: usize,
    pub command_index: Option<usize>,
    pub autonomous_event_index: Option<usize>,
    pub switch_origin: &'a Option<GameSwitchOrigin>,
}

pub(crate) fn validate_hit_parent<T>(
    hits: &[T],
    index: usize,
    parentage: impl Fn(&T) -> HitParentage<'_>,
) -> Result<(), String> {
    let hit = parentage(&hits[index]);
    let Some(parent_index) = hit.parent_hit_index else {
        return Ok(());
    };
    if parent_index >= index {
        return Err("Damage parent must precede its follow-up receipt.".into());
    }
    let parent = parentage(&hits[parent_index]);
    if parent.time_us > hit.time_us
        || parent.actor_index != hit.actor_index
        || parent.target_index != hit.target_index
        || parent.command_index != hit.command_index
        || parent.autonomous_event_index != hit.autonomous_event_index
        || parent.switch_origin != hit.switch_origin
    {
        return Err("Damage follow-up differs from its parent identity.".into());
    }
    Ok(())
}
