//! Supported action families for an explicitly assumed parry at admission.

#[derive(Clone, Copy)]
pub(crate) enum Input {
    Dodge,
    Entry,
}

impl Input {
    pub(crate) fn source(action: &str) -> Result<Self, String> {
        match action {
            "dash" => Ok(Self::Dodge),
            "swap" => Ok(Self::Entry),
            _ => Err("parry requires an owner-supported Dodge or entry switch.".into()),
        }
    }
}

pub(crate) fn validate(character: &str, input: Input) -> Result<(), String> {
    match (character, input) {
        (
            "character:1019"
            | "character:1042"
            | "character:1025"
            | "character:1020"
            | super::exe::ID,
            Input::Dodge,
        )
        | ("character:1054", Input::Entry) => Ok(()),
        _ => Err(format!("Unsupported parry action for {character}.")),
    }
}
