use ntesim_core::kernel::timing::HitlagTracker;

/// Carry constant-rate pauses into the next action without clipping their
/// original start, changing owner, or merging overlaps. Curves remain
/// action-owned and are not inherited by these montage clocks.
pub(crate) fn carry_active_windows(
    tracker: &HitlagTracker,
    now_us: u64,
    label: &str,
) -> Result<HitlagTracker, String> {
    let mut carried = HitlagTracker::default();
    for window in tracker.windows() {
        if window.start_real_us.saturating_add(window.duration_real_us) > now_us {
            carried
                .add_window(window.clone())
                .map_err(|error| format!("{label}: {error:?}"))?;
        }
    }
    Ok(carried)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ntesim_core::kernel::timing::HitlagWindow;

    #[test]
    fn carry_preserves_live_and_future_windows_with_exact_expiry_and_owner_clocks() {
        let mut tracker = HitlagTracker::default();
        for (actor_index, start_real_us, duration_real_us, dilated_rate_ppm) in [
            (0, 0, 10, 0),
            (0, 10, 20, 0),
            (1, 25, 20, 500_000),
            (0, 50, 10, 500_000),
        ] {
            tracker
                .add_window(HitlagWindow {
                    actor_index,
                    start_real_us,
                    duration_real_us,
                    dilated_rate_ppm,
                })
                .unwrap();
        }
        let carried = carry_active_windows(&tracker, 20, "test").unwrap();
        assert_eq!(carried.windows(), &tracker.windows()[1..]);
        assert_eq!(carried.resolve_real_deadline(0, 20, 40).unwrap(), 75);
        assert_eq!(carried.resolve_real_deadline(1, 20, 20).unwrap(), 50);
        let expired = carry_active_windows(&carried, 30, "test").unwrap();
        assert_eq!(expired.windows(), &tracker.windows()[2..]);
        assert_eq!(tracker.windows().len(), 4);
        assert!(
            carry_active_windows(&tracker, 60, "test")
                .unwrap()
                .windows()
                .is_empty()
        );
    }
}
