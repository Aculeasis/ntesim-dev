pub(crate) fn select(command: &mut crate::runtime_api::SourceAbility<'_>) {
    if command.ability_id == "GA_Mint019_UltraSkill" {
        command.cooldown_us = 15_000_000;
    }
}
