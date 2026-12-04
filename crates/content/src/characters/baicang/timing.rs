//! Selected rate-one coordinates and local hitstop from the owner handoff.
use crate::runtime_api::CastContext;

pub(crate) fn primary(ctx: &mut CastContext<'_>, delay: u64, recovery: u64) -> Result<(), String> {
    ctx.set_primary_timing(delay, recovery)
}

pub(crate) const NORMAL_RECOVERY: [u64; 5] = [923724, 840277, 1218687, 1587541, 820279];
pub(crate) const NORMAL_IMPACT: [u64; 5] = [184377, 199754, 166255, 133698, 364066];
pub(super) const MELEE_TARGET_CAP: usize = 12;
pub(super) const SKILL_TARGET_CAP: usize = 20;

pub(crate) fn normal(ctx: &mut CastContext<'_>, stage: usize, packet: &str) -> Result<(), String> {
    let causal = super::clock::accepted(ctx.request);
    let recovery = if causal {
        [894_024, 810_577, 1_158_387, 1_498_441, 790_579][stage]
    } else {
        NORMAL_RECOVERY[stage]
    };
    primary(ctx, NORMAL_IMPACT[stage], recovery)?;
    ctx.scope_primary_capped_aoe_group(packet, MELEE_TARGET_CAP)?;
    if stage == 3 {
        // The two remaining montage notifies, with .0297s of baked pause per prior hit.
        for (index, progress) in [416_531, 649_926].into_iter().enumerate() {
            let offset = progress
                + if causal {
                    0
                } else {
                    (index as u64 + 1) * 29_700
                };
            ctx.schedule_native_capped_aoe_packet(
                packet,
                ctx.time_us
                    .checked_add(offset)
                    .ok_or("Baicang Normal4 time overflow")?,
                MELEE_TARGET_CAP,
            )?;
        }
    }
    Ok(())
}
