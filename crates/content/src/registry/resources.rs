use crate::characters;
use crate::simulation::GameInitialResources;

// Check the public fields in diagnostic order, including for unknown owners.
// The executable roster supplies the IDs and each resource supplies its bounds.
pub(crate) fn validate_initial_resources(
    character: &str,
    level: u32,
    awakening: &ntesim_data::AwakeningSelection,
    initial: &GameInitialResources,
) -> Result<(), String> {
    let require_owner = |owner: &str, message: &str| -> Result<(), String> {
        if character == owner {
            Ok(())
        } else {
            Err(message.into())
        }
    };
    if initial.timepiece.is_some() {
        require_owner(
            characters::hotori::kit::Kit::ID,
            "Fractional initial energy is only supported by Hotori.",
        )?;
        characters::hotori::timepiece::initial_pool(initial.timepiece, 0)?;
    }
    if initial.grains.is_some() || initial.loans.is_some() {
        require_owner(
            characters::chiz::kit::Kit::ID,
            "start_grains/start_loans are only supported by Chiz.",
        )?;
        for value in [initial.grains, initial.loans].into_iter().flatten() {
            characters::chiz::resource::initial_pool(level, awakening, Some(value))?;
        }
    }
    if initial.malice.is_some() {
        require_owner(
            characters::blackbird::kit::Kit::ID,
            "start_malice is only supported by Blackbird.",
        )?;
        characters::blackbird::malice::initial_pool(initial.malice)?;
    }
    if initial.crime.is_some() {
        require_owner(
            characters::chaos::kit::Kit::ID,
            "start_crime is only supported by Chaos.",
        )?;
        characters::chaos::resources::initial_pool(initial.crime)?;
    }
    if initial.power.is_some() {
        require_owner(
            characters::hathor::kit::Kit::ID,
            "start_power is only supported by Hathor.",
        )?;
        characters::hathor::power::initial_pool(initial.power)?;
    }
    if initial.moon.is_some() {
        require_owner(
            characters::iroi::kit::Kit::ID,
            "start_moon is only supported by Iroi.",
        )?;
        characters::iroi::resource::initial_value(initial.moon)?;
    }
    if initial.plot.is_some() {
        require_owner(
            characters::haniel::kit::Kit::ID,
            "start_plot is only supported by Haniel.",
        )?;
        characters::haniel::resource::initial_value(initial.plot, awakening)?;
    }
    if initial.bullets.is_some() {
        require_owner(
            characters::jiuyuan::kit::Kit::ID,
            "start_bullets is only supported by Jiuyuan.",
        )?;
        characters::jiuyuan::resource::initial_value(initial.bullets)?;
    }
    if initial.resonance.is_some() {
        require_owner(
            characters::daffodil::kit::Kit::ID,
            "start_resonance is only supported by Daffodil.",
        )?;
        characters::daffodil::resonance::initial_value(initial.resonance)?;
    }
    if initial.karma.is_some() {
        require_owner(
            characters::adler::kit::Kit::ID,
            "start_karma is only supported by Adler.",
        )?;
        characters::adler::awakenings::initial_karma(initial.karma)?;
    }
    if initial.keys.is_some() {
        require_owner(
            characters::edgar::kit::Kit::ID,
            "start_keys is only supported by Edgar.",
        )?;
        characters::edgar::awakenings::initial_keys(initial.keys)?;
    }
    if initial.stocks.is_some() {
        require_owner(
            characters::chiz::kit::Kit::ID,
            "start_skill_stocks is only supported by Chiz.",
        )?;
        characters::chiz::pressed::initial_stocks(initial.stocks)?;
    }
    if initial.kindling.is_some() {
        require_owner(
            characters::zankou::kit::Kit::ID,
            "start_kindling is only supported by Zankou.",
        )?;
        characters::zankou::passives::initial_kindling(initial.kindling)?;
    }
    if let Some(value) = initial.string_energy {
        require_owner(
            characters::akane::kit::Kit::ID,
            "start_string_energy is only supported by Akane Rin.",
        )?;
        characters::akane::skill::parse_initial_string_energy(value)?;
    }
    Ok(())
}
