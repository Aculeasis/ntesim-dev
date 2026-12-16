use crate::runtime_api::{CallbackContext, CastContext};

/// An admitted parent, retained across switches without retaining source payloads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Source(crate::runtime_api::OwnedAction);

impl Source {
    pub(super) fn command(&self) -> usize {
        self.0.command()
    }
    pub(crate) fn capture(ctx: &CastContext<'_>) -> Result<Self, String> {
        Ok(Self(crate::runtime_api::OwnedAction::capture(ctx)?))
    }

    pub(crate) fn emit(
        &self,
        ctx: &mut CallbackContext<'_>,
        owner: usize,
        effect: &str,
        target: Option<usize>,
        a4_bonus: bool,
    ) -> Result<(), String> {
        self.with_cast(ctx, owner, target.unwrap_or(0), |cast| match target {
            Some(target) if a4_bonus => {
                let group = cast.schedule_native_target_group(effect, target, cast.time_us)?;
                cast.actor.character.haniel_mut()?.a4_extra_group = Some(group);
                Ok(())
            }
            Some(target) => cast.schedule_native_child_packet(effect, target, cast.time_us),
            None => cast
                .schedule_native_autonomous_capped_aoe_packet(
                    effect,
                    cast.time_us,
                    super::DAMAGE_BOX_CAP,
                )
                .map(|_| ()),
        })
    }

    pub(super) fn activate_ace(
        &self,
        ctx: &mut CallbackContext<'_>,
        owner: usize,
    ) -> Result<(), String> {
        self.with_cast(ctx, owner, 0, |cast| {
            super::hootie::capture_burst(cast)?;
            super::skill::activate_ace(cast)
        })?;
        super::hootie::schedule_expiry(ctx, owner)
    }

    pub(super) fn cannon(
        &self,
        ctx: &mut CallbackContext<'_>,
        owner: usize,
        primary: Option<usize>,
    ) -> Result<(), String> {
        self.with_cast(ctx, owner, primary.unwrap_or(0), |cast| {
            if let Some(primary) = primary {
                cast.schedule_native_target_group(super::cannon::PACKET, primary, cast.time_us)?;
            } else {
                cast.schedule_native_autonomous_capped_aoe_packet(
                    super::cannon::PACKET,
                    cast.time_us,
                    super::DAMAGE_BOX_CAP,
                )?;
            }
            Ok(())
        })
    }

    fn with_cast<T>(
        &self,
        ctx: &mut CallbackContext<'_>,
        owner: usize,
        target: usize,
        apply: impl FnOnce(&mut CastContext<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        self.0.with_cast(ctx, owner, target, apply)
    }
}
