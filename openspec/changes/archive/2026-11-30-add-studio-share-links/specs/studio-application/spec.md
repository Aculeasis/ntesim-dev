# Studio Application Spec Delta

## ADDED Requirements

### Requirement: Share a Team List entry

Each Team List entry SHALL offer an independent, keyboard-accessible copy-link button in the lower-right corner. A team link SHALL use the `#t/<id>` fragment and identify a selectable entry by its existing URL-safe catalog ID. Updating the entry's source, label, or filename SHALL preserve the link while the catalog ID remains assigned to the team.

#### Scenario: Copy from the team card
- **WHEN** the user activates the copy-link button by pointer or keyboard
- **THEN** Studio attempts to copy the team link and keeps Team List open with its current selection and filters
- **AND** the action does not open the team, replace the editor source, or start execution

#### Scenario: Open a previously shared team
- **GIVEN** a team link was copied before its team's source was updated
- **WHEN** the recipient opens the link on a deployment containing the updated entry
- **THEN** Simulator loads the complete updated source stored for that ID

### Requirement: Share the current script

Studio SHALL offer `Copy script link` immediately below `Export script` in Tools. A script link SHALL use `#s/<payload>` and carry a self-contained compressed snapshot of the entire current editor source, with a single URL-safe payload segment.

#### Scenario: Share edited source
- **GIVEN** the current editor source is empty or includes changes, comments, Unicode text, or current diagnostics
- **WHEN** the user copies a script link and the recipient opens it
- **THEN** Simulator loads the same source with its original whitespace and line endings and shows normal editor diagnostics
- **AND** the link can be opened in a fresh session without the sender's local data

#### Scenario: Bound script links
- **WHEN** a script would produce a link longer than 8,192 characters or its UTF-8 source would exceed 262,144 bytes
- **THEN** Studio explains that the script is too large to share by link and points to `Export script`
- **AND** Studio does not copy an oversized or truncated link

### Requirement: Copy feedback for share links

Studio SHALL confirm successful share-link clipboard writes with visible and screen-reader-accessible feedback. If Studio can create the link but clipboard writing fails or is unavailable, it SHALL offer the complete link for manual copying.

#### Scenario: Confirm the clipboard write
- **WHEN** clipboard writing succeeds after a Team List or Tools copy action
- **THEN** Studio announces that the link was copied in the active UI

#### Scenario: Offer manual copying
- **WHEN** the link is ready and clipboard writing fails or is unavailable
- **THEN** Studio provides a selectable link and explains how to copy it manually

### Requirement: Open shared scenarios on the current Studio deployment

Share links SHALL use the current Studio origin and installation path. Opening either share link SHALL load the source into Simulator as a temporary editable draft and require an explicit Run to execute. The locally saved draft SHALL remain available until the user explicitly saves the shared draft locally.

#### Scenario: Open a direct link from a deployment subpath
- **GIVEN** Studio is served beneath a subpath on a host
- **WHEN** the user copies either kind of link and opens or reloads it in a browser
- **THEN** the link opens under the same host and subpath and shows the linked source in Simulator
- **AND** Studio resolves the share fragment locally

#### Scenario: Keep the recipient's own draft
- **GIVEN** the recipient has an existing local draft
- **WHEN** the recipient opens or edits a shared scenario
- **THEN** the editor displays the temporary draft and offers to save it locally
- **AND** opening Studio without a share link restores the existing local draft unless the user explicitly saved the shared text
- **AND** previous executions continue to identify the source that produced them

#### Scenario: Follow a link in an already open Studio
- **WHEN** browser navigation changes the share fragment without reloading the page
- **THEN** Studio applies the newest valid navigation and an outdated decode cannot replace its source
- **AND** if simulation or sample execution is active, Studio explains that the user must finish or stop it before opening the share link and leaves the execution intact

### Requirement: Safely reject invalid share links

Studio SHALL show readable errors for unknown team IDs, unsupported script payloads, malformed link data and size violations before replacing the editor source. It SHALL reject script links exceeding 8,192 characters before decoding and cap decoded UTF-8 output and decompressor window at 262,144 bytes before oversized allocations occur.

#### Scenario: Invalid or obsolete link
- **WHEN** the user opens an unknown team ID, unsupported payload, corrupt or invalid UTF-8 script data, or an oversized link
- **THEN** Studio shows the applicable error and preserves the current editor source, saved draft and results
- **AND** the user can subsequently open a valid share link

#### Scenario: Limit compressed input with untrusted size metadata
- **WHEN** compressed data asks for excessive workspace, declares an oversized decoded script, or attempts to exceed its declared output capacity
- **THEN** Studio rejects it without allocating oversized output or workspace
