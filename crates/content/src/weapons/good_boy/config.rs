pub(crate) fn validate_config(
    proc: &crate::simulation::GearProcConfig,
    ctx: &crate::gear::validation::ConfigContext<'_>,
) -> Result<crate::gear::validation::ProcValidation, String> {
    let crate::simulation::GearProcConfig::GoodBoyTeamAtk {
        team_atk_bonus,
        duration_us,
        control_atk_bonus,
    } = proc
    else {
        return Err("equipment validator received the wrong proc kind".into());
    };
    let actor = ctx.actor;
    let i = ctx.actor_index;
    use crate::simulation::ExactFraction;
    if actor.weapon_id != "weapon:fork_mofeikesi" {
        return Err(format!(
            "actor {i} Good Boy proc requires equipped weapon:fork_mofeikesi"
        ));
    }
    ExactFraction::from_ratio(*team_atk_bonus)?;
    ExactFraction::from_ratio(*control_atk_bonus)?;
    if *duration_us == 0 {
        return Err("Good Boy requires a positive duration".into());
    }
    Ok(crate::gear::validation::ProcValidation {
        kind: "good_boy",
        duration_us: *duration_us,
    })
}
