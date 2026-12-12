//! Supported action families for an explicitly assumed parry at admission.

#[derive(Clone, Copy, PartialEq, Eq)]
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
    if crate::registry::lookup_kit(character).and_then(|kit| kit.parry_input()) == Some(input) {
        Ok(())
    } else {
        Err(format!("Unsupported parry action for {character}."))
    }
}
