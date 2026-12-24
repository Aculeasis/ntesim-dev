use super::*;
use crate::simulation::GamePlungeInput;

impl RotationCompiler<'_> {
    pub(super) fn plunge_input(
        &mut self,
        action: &ActionInvocation,
    ) -> Result<Option<GamePlungeInput>, Diagnostic> {
        if action.action != "plunge" {
            return Ok(None);
        }
        let mut landing_delay_us = None;
        let mut height_bonus = None;
        for field in &action.params {
            let (key, expression) = (&field.key, &field.value);
            match key.as_str() {
                "target" => {}
                "hold" => {
                    return Err(failure(
                        "Plunge hold requires native live source execution.".into(),
                        &expression.range,
                    ));
                }
                "airtime" if landing_delay_us.is_none() => {
                    landing_delay_us = Some(
                        crate::dsl::action_parameters::plunge_airtime(&self.eval(expression)?)
                            .map_err(|message| failure(message, &expression.range))?,
                    );
                }
                "height_bonus%" if height_bonus.is_none() => {
                    height_bonus = Some(
                        crate::dsl::action_parameters::plunge_height(&self.eval(expression)?)
                            .map_err(|message| failure(message, &expression.range))?,
                    );
                }
                _ => {
                    return Err(failure(
                        format!("Unsupported or repeated plunge parameter '{key}'."),
                        &field.loc,
                    ));
                }
            }
        }
        Ok(Some(GamePlungeInput {
            landing_delay_us: landing_delay_us
                .ok_or_else(|| failure("plunge requires airtime.".into(), &action.loc))?,
            height_bonus: height_bonus
                .ok_or_else(|| failure("plunge requires height_bonus%.".into(), &action.loc))?,
        }))
    }
}
