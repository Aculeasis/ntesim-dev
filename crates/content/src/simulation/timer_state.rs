//! Checked projections for cached absolute deadlines and phase anchors.

pub(crate) fn future(deadline: &mut u64, from: u64, delta: u64) -> Result<(), String> {
    if *deadline > from {
        anchor(deadline, delta)?;
    }
    Ok(())
}
pub(crate) fn anchor(time: &mut u64, delta: u64) -> Result<(), String> {
    *time = time
        .checked_add(delta)
        .ok_or("paused owner timer projection overflow")?;
    Ok(())
}

pub(crate) fn shift_runtime_deadline(
    deadline: &mut u64,
    from: u64,
    delta: u64,
) -> Result<(), String> {
    if *deadline > from {
        *deadline = deadline
            .checked_add(delta)
            .ok_or("paused timer projection overflow")?;
    }
    Ok(())
}
