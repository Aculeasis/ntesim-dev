pub(crate) fn validate_config(
    proc: &crate::simulation::GearProcConfig,
    ctx: &crate::gear::validation::ConfigContext<'_>,
) -> Result<crate::gear::validation::ProcValidation, String> {
    let crate::simulation::GearProcConfig::RagingFlames {
        lakshana_bonus,
        redirect_ultimate_bonus,
        redirect_skill_stack_bonus,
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
        .eq_ignore_ascii_case("weapon:fork_wushoutieyu")
    {
        return Err(format!(
            "actor {i} Raging Flames proc requires equipped weapon:fork_wushoutieyu"
        ));
    }
    for value in [
        *lakshana_bonus,
        *redirect_ultimate_bonus,
        *redirect_skill_stack_bonus,
    ] {
        ExactFraction::from_ratio(value)?;
    }
    if *duration_us == 0 {
        return Err("Raging Flames requires a positive duration".into());
    }
    Ok(crate::gear::validation::ProcValidation {
        kind: "raging_flames",
        duration_us: *duration_us,
    })
}
