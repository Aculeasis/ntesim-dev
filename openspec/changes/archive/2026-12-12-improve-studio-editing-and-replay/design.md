## Context

The editor script remains authoritative for experienced players. Team browsing and replay also serve readers who skip the code. Keep the report, chart presentation, terminology (except Replay), timing defaults and Team list features intact.

## Decisions

- Store named local scripts and active selection together with editor preferences in the current local configuration. Keep existing saved text, including invalid drafts. Open teams and imports as separate work without overwriting another script. Shared links remain temporary until saved. Expose open, rename, duplicate and return to earlier scripts. Surface storage failures. Prevent stale tabs from silently overwriting newer work.
- Edit one actor through a typed Rust request over the existing WASM boundary. Use parsed source positions, preserve surrounding text and revalidate the candidate before applying. Preserve optional parameters and manual stats. Keep the last valid preview read-only and explicitly stale while compilation fails. Link diagnostics at Run and in the editor without changing text geometry.
- Compact the shell and contextual help. Show run/draft differences and distinguish actions for the draft from report export without redesigning Results. Reset scroll once on entry to a new report. On phones move build information into a disclosure, shorten cards, prioritize DPS and allow code collapse and wrapping.
- Retain the existing action legend and filters but surface them above the lanes. Use a time window with zoom, navigation and explicit interval selection. Bound dense markers and retain exact event selection and per-event stepping. A timeline interaction opens Replay near the chosen absolute time in a specific delivered seed. Aggregate peaks are not exact events. Preserve the selected seed when possible and handle shorter runs, relative clock plateaus and new runs.
- Keep Studio help local and link to relevant sections. No new replay launch button, comparison flow, Team list functionality, or report layout redesign.

## Risks and verification

Exercise Unicode, inline comments, unbounded rotations, empty equipment, invalid edits and non-contiguous awakenings. Verify storage round trips, shared links, keyboard controls, navigation, dense timelines, narrow and desktop layout and real Worker delivery. Reuse existing Rust, web and browser boundaries.
