use super::parameters::PARAMETERS;
use crate::runtime_api::{BreakModifiers, BreakRepeat, DamageSourceContext};
use crate::simulation::ExactFraction as F;

pub(crate) fn modifiers(ctx: &DamageSourceContext<'_>) -> Result<BreakModifiers, String> {
    let config = ctx.config;
    let stacks = super::insight::stacks(ctx)?;
    let repeat = if stacks > 0 {
        // Insight adds one hit by default. A5 counts that same hit per stack.
        Some(BreakRepeat {
            count: if config.awakening.has_effect(5) {
                stacks
            } else {
                1
            },
            extra_bonus: if config.awakening.has_effect(4) {
                PARAMETERS
                    .a4_break_damage_per_insight
                    .mul(F::new(u128::from(stacks), 1)?)?
            } else {
                F::default()
            },
            consumed_status: (!config.awakening.has_effect(3)).then(|| {
                (
                    super::insight::status_id(ctx.target_index),
                    super::insight::SOURCE,
                )
            }),
        })
    } else {
        None
    };
    Ok(BreakModifiers {
        damage_bonus: PARAMETERS.break_damage_bonus,
        repeat,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a6_remains_personal_while_r6_is_supplied_by_the_target_callback() {
        let mut request = crate::simulation::tests::research_request();
        request.actors[0].character_id = "character:1054".into();
        request.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(6);
        let state = crate::simulation::state::GameSimulatorState::new(&request);
        let source = DamageSourceContext {
            time_us: 0,
            world_time_us: 0,
            config: &request.actors[0],
            actor: &state.actors[0],
            actor_index: 0,
            target_index: 0,
            buffs: &state.buffs,
        };
        let modifiers = modifiers(&source).unwrap();
        assert_eq!(
            crate::registry::defense_ignore(&source).unwrap(),
            F::new(3, 20).unwrap()
        );
        assert_eq!(modifiers.damage_bonus, F::new(1, 5).unwrap());
        assert!(modifiers.repeat.is_none());
    }
}
