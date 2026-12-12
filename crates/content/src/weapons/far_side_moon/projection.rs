use crate::build::{compile_weapon_values, finish_weapon_projection, ratio, weapon_seconds_to_us};
use crate::simulation::{ExactFraction, GameActorConfig, GearProcConfig};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) fn project(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    actor: &mut GameActorConfig,
    positions: &[usize],
) -> Result<Value, String> {
    crate::build::equipped_item(tables, actor, "fork_prism", "Far Side of the Moon")?;
    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Far Side of the Moon")?;
    let expected = [
        ("buff_Prism_CritUp", true),
        ("buff_Prism_DamageUp1", true),
        ("buff_Prism_DamageUp2", true),
        ("buff_Prism_LakshanaUp", true),
        ("buff_Prism_DamageUp2_CD", false),
    ];
    parameters.check_members(&expected)?;
    let parameter = |name: &str| parameters.fraction(name);
    let duration_us = weapon_seconds_to_us(
        parameter("buff_Prism_DamageUp2_CD")?,
        "Far Side of the Moon duration",
    )?;
    let proc = GearProcConfig::FarSideMoon {
        crit_rate_bonus: ratio(parameter("buff_Prism_CritUp")?)?,
        skill_damage_per_stack: ratio(
            parameter("buff_Prism_DamageUp1")?
                .div(ExactFraction::new(u128::from(super::MAX_SKILL_STACKS), 1)?)?,
        )?,
        basic_attack_damage_bonus: ratio(parameter("buff_Prism_DamageUp2")?)?,
        lakshana_damage_bonus: ratio(parameter("buff_Prism_LakshanaUp")?)?,
        duration_us,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":true,
        "runtime_evidence":"Continuing Daffodil sources exercise Basic Attack stack generation and Redirect Skill delivery at all five refinements. Akane Rin's native source exercises both triggers. A controlled Lakshana packet test checks the overlap bonus and its expiry.",
        "known_gaps":"Released descriptions supply stacking and overlap behavior beyond the frozen client exports. Shared stack refresh at cap, world-time duration, positive HP loss and equal-time grant order are model assumptions. Damage categories approximate the native Skill and Melee tags."}),
    )
}
