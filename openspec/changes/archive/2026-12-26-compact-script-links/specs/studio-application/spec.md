# Spec Delta

## MODIFIED Requirements

### Requirement: Share links

Studio SHALL support [team, Full and Short script links](../../../../../specs/studio-application/reference.md#share-links) on the current deployment. Offer Full and Short beside Copy script link and explain what each preserves. Copying SHALL leave execution, draft, list and filters intact. Announce success accessibly, offer manual copying on clipboard failure and suggest Save script for oversized sources.

#### Scenario: Share a compact profile
- **WHEN** a user copies a Short link to an edited profile and opens it elsewhere
- **THEN** restore the same ordered tokens, including quoted text and exact numeric literals, with consistent spacing, line breaks and block indentation
- **AND** omit comments including the title and original layout, independently of any current preset

#### Scenario: Share an exact draft
- **WHEN** a user opens a Full link or an existing exact script link
- **THEN** restore the source unchanged, including comments, line endings and unfinished text

#### Scenario: Open a shared draft
- **WHEN** the user opens a valid fragment
- **THEN** handle only the latest navigation locally, preserve earlier work and show an editable temporary draft with ordinary diagnostics without running

#### Scenario: Rejected navigation
- **WHEN** a link is invalid, exceeds a decoding bound or arrives during execution
- **THEN** explain the cause, preserve current and saved drafts, execution and results and allow retry
