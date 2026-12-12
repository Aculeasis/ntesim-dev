pub(crate) fn validate_config(
    proc: &crate::simulation::GearProcConfig,
    ctx: &crate::gear::validation::ConfigContext<'_>,
) -> Result<crate::gear::validation::ProcValidation, String> {
    let crate::simulation::GearProcConfig::EternalWaltz {
        max_hp_bonus,
        mental_bonus,
        duration_us,
    } = proc
    else {
        return Err("equipment validator received the wrong proc kind".into());
    };
    let actor = ctx.actor;
    let i = ctx.actor_index;
    use crate::simulation::ExactFraction;
    if !actor.weapon_id.eq_ignore_ascii_case("weapon:fork_Arachne") {
        return Err(format!(
            "actor {i} Eternal Waltz proc requires equipped weapon:fork_Arachne"
        ));
    }
    ExactFraction::from_ratio(*max_hp_bonus)?;
    ExactFraction::from_ratio(*mental_bonus)?;
    if *duration_us == 0 {
        return Err("Eternal Waltz requires positive duration".into());
    }
    Ok(crate::gear::validation::ProcValidation {
        kind: "eternal_waltz",
        duration_us: *duration_us,
    })
}
