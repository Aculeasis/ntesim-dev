use crate::runtime_api::CastContext;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) clock: Option<Box<super::clock::Clock>>,
    pub(crate) membership: Option<super::stats::Membership>,
    pub(crate) out_of_combat: bool,
    pub(crate) riposte_ready_us: Option<u64>,
    pub(crate) normal_stage: usize,
    pub(crate) normal_started_us: Option<u64>,
    pub(crate) hootie_until_us: Option<u64>,
    pub(super) hootie_created_us: u64,
    pub(crate) paranormal_ace_until_us: Option<u64>,
    pub(crate) hootie_atk_add: Option<crate::simulation::ExactFraction>,
    pub(crate) hootie_source: Option<Box<super::owned_packet::Source>>,
    pub(super) hootie_generation: u64,
    pub(crate) ace_source: Option<Box<super::owned_packet::Source>>,
    pub(crate) token: Option<Box<super::hootie::Token>>,
    pub(super) a4_extra_group: Option<String>,
    pub(crate) harmony: u8,
    pub(crate) harmony_ready_us: u64,
    pub(crate) plot: u8,
    pub(crate) plot_cap: u8,
}

// The consumed Global Haniel_Skill_AtkAdd and Haniel_UltraSkill_AtkAdd
// rows are identical at all 13 authored talent coordinates: .10, .11, ... .22.
// Keep only the exact ratio and supported domain, without source curve metadata.
fn team_atk_ratio(coordinate: u32) -> Result<crate::simulation::ExactFraction, String> {
    if !(1..=13).contains(&coordinate) {
        return Err("Haniel team ATK talent coordinate must be in 1..=13".into());
    }
    crate::simulation::ExactFraction::new(u128::from(coordinate) + 9, 100)
}

pub(super) fn flat_team_atk(
    ctx: &CastContext<'_>,
) -> Result<crate::simulation::ExactFraction, String> {
    let config = ctx.config;
    // Both custom magnitudes look up GA_Haniel_Skill, including Ace's.
    let tier = ntesim_data::skill_levels::breakthrough(
        &config.character_id,
        config.character_level,
        config.character_max_level,
    )?;
    let index = crate::build::skill_levels::effective_skill_array_index(
        ntesim_data::skill_levels::frozen::tables(),
        &config.character_id,
        super::clock::SKILL,
        config
            .talent_levels
            .map_or(config.purchased_skill_level, |levels| levels[1]),
        tier,
        &config.awakening,
    )?;
    crate::simulation::ExactFraction::new(config.static_stats.base_atk.into(), 1)?
        .mul(team_atk_ratio(index + 1)?)
}

pub(super) fn activate_ace(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let duration_us = 10_000_000;
    let new_ace_until = ctx
        .time_us
        .checked_add(duration_us)
        .ok_or("Haniel Paranormal Ace deadline overflow")?;
    let (hootie_until_current, ace_until_current, hootie_atk_add) = {
        let state = ctx.actor.character.haniel_mut()?;
        (
            state.hootie_until_us,
            state.paranormal_ace_until_us,
            state.hootie_atk_add,
        )
    };
    let hootie_remaining = hootie_until_current
        .filter(|deadline| *deadline > ctx.time_us)
        .map(|deadline| {
            let old_ace_until = ace_until_current.filter(|ace| *ace > ctx.time_us);
            deadline.saturating_sub(old_ace_until.unwrap_or(ctx.time_us))
        });
    if let Some(remaining) = hootie_remaining {
        let hootie_until = new_ace_until
            .checked_add(remaining)
            .ok_or("Haniel Hootie deadline overflow")?;
        ctx.actor.character.haniel_mut()?.hootie_until_us = Some(hootie_until);
        ctx.refresh_buff(
            "haniel.hootie_team_atk",
            ntesim_core::buffs::dispatch::BuffRecipient::TeamAll,
            hootie_until
                .checked_sub(ctx.time_us)
                .ok_or("Haniel Hootie deadline precedes cast")?,
            BTreeMap::from([(
                "atk_add".into(),
                hootie_atk_add.ok_or("Haniel Hootie grant missing")?,
            )]),
        )?;
    }
    // Buff_Haniel_Skill_UltraSkill also adds the Burst curve directly to AtkAdd.
    let burst_rank = ctx
        .native_array_index
        .and_then(|i| u32::try_from(i).ok())
        .and_then(|i| i.checked_add(1))
        .ok_or("Haniel Ace requires an admitted Ultimate coordinate")?;
    let burst_grant = flat_team_atk(ctx)?.add(team_atk_ratio(burst_rank)?)?;
    ctx.refresh_buff(
        "haniel.paranormal_ace_team_atk",
        ntesim_core::buffs::dispatch::BuffRecipient::TeamAll,
        duration_us,
        BTreeMap::from([("atk_add".into(), burst_grant)]),
    )?;
    ctx.actor.character.haniel_mut()?.paranormal_ace_until_us = Some(new_ace_until);
    // Timed awakening modifiers expire through the shared buff manager.
    let mut self_stats = BTreeMap::new();
    if ctx.config.awakening.has_effect(3) {
        self_stats.insert(
            "crit_rate_bonus".into(),
            crate::simulation::ExactFraction::new(1, 5)?,
        );
    }
    if ctx.config.awakening.has_effect(5) {
        self_stats.insert(
            "damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_PSYCHE".into(),
            crate::simulation::ExactFraction::new(3, 10)?,
        );
    }
    if !self_stats.is_empty() {
        ctx.refresh_buff(
            "haniel.paranormal_ace_self",
            ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
            duration_us,
            self_stats,
        )?;
    }
    if ctx.config.awakening.has_resonance_6() {
        ctx.refresh_buff(
            "haniel.paranormal_ace_team",
            ntesim_core::buffs::dispatch::BuffRecipient::TeamAll,
            duration_us,
            BTreeMap::from([(
                "crit_damage_bonus".into(),
                crate::simulation::ExactFraction::new(3, 25)?,
            )]),
        )?;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != "character:1020" {
        return Ok(());
    }
    super::clock::cast(ctx)
}

impl crate::characters::OwnerState for State {
    fn normal_recheck(&self, now: u64, _: Option<u64>) -> Option<u64> {
        crate::characters::normal::queued_recheck(
            self.normal_stage,
            self.normal_started_us,
            super::clock::controls::normal_window(self)?,
            now,
        )
    }
    fn normal_stage(&self, now: u64) -> Option<usize> {
        if self.clock.is_some() {
            Some(super::clock::controls::normal_stage(self, now, true))
        } else {
            None
        }
    }
    fn resources(&self, out: &mut crate::characters::ResourceSummaries) {
        crate::characters::state::write_resources(
            out,
            [
                (
                    "haniel.harmony",
                    ntesim_core::kernel::state::Pool::new(u64::from(self.harmony), 3)
                        .expect("Harmony below four"),
                ),
                (
                    "haniel.plot_armor",
                    ntesim_core::kernel::state::Pool::new(
                        u64::from(self.plot),
                        u64::from(self.plot_cap.max(4)),
                    )
                    .expect("Plot Armor capped"),
                ),
            ],
        );
    }
    fn deployment(&self, _now: u64) -> Option<(&'static str, u64)> {
        self.hootie_until_us.map(|end| ("hootie", end))
    }

    fn deployment_suspended(&self, now: u64) -> bool {
        self.paranormal_ace_until_us
            .is_some_and(|until| until > now)
    }

    fn pause_owner_timers(
        &mut self,
        from: u64,
        delta: u64,
        world: bool,
        object: bool,
    ) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        if world && let Some(token) = &mut self.token {
            future(&mut token.until, from, delta)?;
        }
        if world && let Some(deadline) = &mut self.riposte_ready_us {
            future(deadline, from, delta)?;
        }
        // Ace suspends Hootie's object lifetime for its full World duration.
        let ace = self.deployment_suspended(from);
        if (object || (world && ace))
            && let Some(deadline) = &mut self.hootie_until_us
        {
            future(deadline, from, delta)?;
        }
        if world && let Some(deadline) = &mut self.paranormal_ace_until_us {
            future(deadline, from, delta)?;
        }
        if world {
            future(&mut self.harmony_ready_us, from, delta)?;
        }
        Ok(())
    }

    fn pause_owner_action(
        &mut self,
        owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        if let Some(clock) = &mut self.clock {
            clock.global_freeze(owner, start, duration)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod parameter_tests {
    use super::team_atk_ratio;
    use crate::simulation::ExactFraction;

    #[test]
    fn team_atk_has_exact_talent_endpoints_and_no_extrapolation() {
        for (level, numerator, denominator) in [(1, 1, 10), (8, 17, 100), (9, 9, 50), (13, 11, 50)]
        {
            assert_eq!(
                team_atk_ratio(level).unwrap(),
                ExactFraction::new(numerator, denominator).unwrap()
            );
        }
        for level in [0, 14, u32::MAX] {
            assert!(team_atk_ratio(level).is_err());
        }
    }
}
