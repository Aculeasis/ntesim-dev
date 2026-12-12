pub(crate) fn validate_config(
    proc: &crate::simulation::GearProcConfig,
    ctx: &crate::gear::validation::ConfigContext<'_>,
) -> Result<crate::gear::validation::ProcValidation, String> {
    let crate::simulation::GearProcConfig::OraoraBasicAttackDamage {
        damage_bonus_per_stack,
        duration_us,
    } = proc
    else {
        return Err("equipment validator received the wrong proc kind".into());
    };
    let actor = ctx.actor;
    let i = ctx.actor_index;
    use crate::simulation::ExactFraction;
    if !actor
        .weapon_id
        .eq_ignore_ascii_case("weapon:fork_oulaquantao")
    {
        return Err(format!(
            "actor {i} Oraora! proc requires equipped weapon:fork_oulaquantao"
        ));
    }
    ExactFraction::from_ratio(*damage_bonus_per_stack)?;
    if *duration_us == 0 {
        return Err("Oraora! requires a positive duration".into());
    }
    Ok(crate::gear::validation::ProcValidation {
        kind: "oraora",
        duration_us: *duration_us,
    })
}
