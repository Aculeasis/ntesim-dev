pub(crate) fn select(command: &mut crate::simulation::GameActionCommand) {
    if let crate::simulation::GameActionCommand::InvokeAbility {
        ability_id,
        cooldown_us,
        ..
    } = command
        && ability_id == "GA_Mint019_UltraSkill"
    {
        *cooldown_us = 15_000_000;
    }
}
