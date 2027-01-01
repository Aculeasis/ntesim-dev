use crate::registry::traits::{CharacterKit, EnergyPolicy};

// Most native IDs differ only in their last two bytes. Select candidates
// by those bytes and still verify the complete ID, including the prefix.
const fn kit_suffix(id: &str) -> u16 {
    match id.as_bytes().last_chunk::<2>() {
        Some(bytes) => u16::from_be_bytes(*bytes),
        None => 0,
    }
}

// One executable binding per owner. Catalog presence alone does not imply a kit.
macro_rules! roster {
    ($($id:expr => $variant:ident($state:ty), $owner:ident;)+) => {
        $(impl super::$owner::kit::Kit {
            pub(crate) const ID: &'static str = $id;
            const SUFFIX: u16 = kit_suffix(Self::ID);
        })+
        #[derive(Clone, Debug)]
        pub(crate) enum RuntimeState {
            Generic,
            $($variant($state),)+
        }
        pub(crate) fn lookup_kit(character_id: &str) -> Option<&'static dyn CharacterKit> {
            match kit_suffix(character_id) {
                $(super::$owner::kit::Kit::SUFFIX if character_id == $id =>
                    Some(&super::$owner::kit::Kit),)+
                _ => None,
            }
        }
        impl RuntimeState {
            pub(crate) fn new(character_id: &str) -> Self {
                match kit_suffix(character_id) {
                    $(super::$owner::kit::Kit::SUFFIX if character_id == $id =>
                        Self::$variant(Default::default()),)+
                    _ => Self::Generic,
                }
            }
            pub(crate) fn kit(&self) -> Option<&'static dyn CharacterKit> {
                match self {
                    $(Self::$variant(_) => Some(&super::$owner::kit::Kit),)+
                    Self::Generic => None,
                }
            }
            // These queries run for every party member at an event or grant.
            // Direct dispatch lets all the default implementations fold together.
            #[inline]
            pub(crate) fn keeps_buds_running(&self, now: u64) -> bool {
                match self {
                    $(Self::$variant(state) => OwnerState::keeps_buds_running(state, now),)+
                    Self::Generic => false,
                }
            }
            #[inline]
            pub(crate) fn owner_energy(&self) -> Option<&dyn crate::runtime_api::OwnerEnergy> {
                match self {
                    $(Self::$variant(state) => OwnerState::energy(state),)+
                    Self::Generic => None,
                }
            }
            #[inline]
            pub(crate) fn accepts_shared_energy(&self) -> bool {
                match self {
                    $(Self::$variant(_) => EnergyPolicy::accepts_shared_energy(&super::$owner::kit::Kit),)+
                    Self::Generic => true,
                }
            }
            pub(crate) fn owner_state(&self) -> Option<&dyn OwnerState> {
                match self {
                    $(Self::$variant(state) => Some(state),)+
                    Self::Generic => None,
                }
            }
            pub(crate) fn owner_state_mut(&mut self) -> Option<&mut dyn OwnerState> {
                match self {
                    $(Self::$variant(state) => Some(state),)+
                    Self::Generic => None,
                }
            }
            pub(super) fn ordinary_stage(&self, now: u64) -> Option<usize> {
                match self {
                    $(Self::$variant(state) => Some(OwnerState::normal_stage(state, now)
                        .unwrap_or_else(|| super::normal::after_gap(
                            state.normal_stage, state.normal_started_us, now,
                        ))),)+
                    Self::Generic => None,
                }
            }
            /// Replay restores ordinary fields without undoing other cast effects.
            pub(crate) fn normal_chain_fields(&mut self) -> Option<(&mut usize, &mut Option<u64>)> {
                match self {
                    $(Self::$variant(state) => Some((&mut state.normal_stage, &mut state.normal_started_us)),)+
                    Self::Generic => None,
                }
            }
        }
    };
}

roster! {
    "character:1033" => Adler(super::adler::awakenings::State), adler;
    "character:1057" => Akane(Box<super::akane::skill::State>), akane;
    "character:1070" => Aurelia(super::aurelia::awakenings::State), aurelia;
    "character:1023" => Baicang(super::baicang::awakenings::State), baicang;
    "character:1042" => Blackbird(Box<super::blackbird::skill::State>), blackbird;
    "character:1071" => Chaos(Box<super::chaos::skill::State>), chaos;
    "character:1073" => Chiz(super::chiz::awakenings::State), chiz;
    "character:1054" => Daffodil(super::daffodil::awakenings::State), daffodil;
    "character:1021" => Edgar(super::edgar::awakenings::State), edgar;
    "character:1090" => Elyms(Box<super::elyms::skill::State>), elyms;
    super::exe::ID => Exe(Box<super::exe::State>), exe;
    "character:1039" => Fadia(super::fadia::skill::State), fadia;
    "character:1020" => Haniel(super::haniel::skill::State), haniel;
    "character:1025" => Hathor(super::hathor::awakenings::State), hathor;
    "character:1052" => Hotori(super::hotori::awakenings::State), hotori;
    "character:1075" => Iroi(super::iroi::awakenings::State), iroi;
    "character:1055" => Jiuyuan(super::jiuyuan::skill::State), jiuyuan;
    "character:1004" => Lacrimosa(super::lacrimosa::skill::State), lacrimosa;
    "character:1072" => Linko(super::linko::awakenings::State), linko;
    "character:1019" => Mint(super::mint::skill::State), mint;
    "character:1010" => Nanally(super::nanally::awakenings::State), nanally;
    super::nitsa::ID => Nitsa(Box<super::nitsa::State>), nitsa;
    "character:1003" => Sakiri(super::sakiri::awakenings::State), sakiri;
    "character:1076" => Shinku(super::shinku::awakenings::State), shinku;
    "character:1008" => Skia(super::skia::skill::State), skia;
    "character:1036" => Zankou(super::zankou::state::State), zankou;
    "character:1046" => Zero(super::zero::awakenings::State), zero;
}

#[test]
fn roster_requires_the_complete_identifier() {
    assert!(lookup_kit("character:1033").is_some());
    for other in [
        "",
        "3",
        "33",
        "character:1133",
        "character:1033\0",
        "CHARACTER:1033",
    ] {
        assert!(lookup_kit(other).is_none());
        assert!(matches!(RuntimeState::new(other), RuntimeState::Generic));
    }
}

impl RuntimeState {
    /// Integer replacement bases captured by the owner at settlement.
    /// No slice means the primary base applies to all surviving lanes.
    pub(crate) fn companion_damage_bases(
        &self,
        command: usize,
        effect: &str,
        packet_group: Option<&str>,
    ) -> Option<&[u128]> {
        match self {
            Self::Chiz(state) => state
                .pressed
                .as_ref()?
                .coin_bases(command, effect, packet_group),
            _ => None,
        }
    }

    /// Review every owner for independent RNG, HP reads and damage feedback.
    /// The group verifies positive contact and target HP above half throughout.
    pub(crate) fn shares_hit_control(
        &self,
        config: &crate::simulation::GameActorConfig,
        targets: usize,
        solo: bool,
    ) -> bool {
        match self {
            Self::Generic => false,
            // Separate market ledgers guard debt, interest and Coin admission.
            Self::Chiz(_) => true,
            // Scorch checks Temperance eligibility when the effect first fires.
            Self::Adler(_) => true,
            // The Exe branch targets minimum HP. With one target and the
            // half-HP guard both targeting and execution are invariant.
            Self::Exe(_) => targets == 1,
            Self::Iroi(_) => !config.awakening.has_effect(2),
            // A5 bounds proportional HP loss only in the absence of other
            // owners' target cap changes and transfers.
            Self::Lacrimosa(_) => solo || !config.awakening.has_effect(5),
            Self::Akane(_)
            | Self::Aurelia(_)
            | Self::Baicang(_)
            | Self::Blackbird(_)
            | Self::Chaos(_)
            | Self::Daffodil(_)
            | Self::Edgar(_)
            | Self::Elyms(_)
            | Self::Fadia(_)
            | Self::Haniel(_)
            | Self::Hathor(_)
            | Self::Hotori(_)
            | Self::Jiuyuan(_)
            | Self::Linko(_)
            | Self::Mint(_)
            | Self::Nanally(_)
            | Self::Nitsa(_)
            | Self::Sakiri(_)
            | Self::Shinku(_)
            | Self::Skia(_)
            | Self::Zankou(_)
            | Self::Zero(_) => true,
        }
    }

    pub(crate) fn reset_normal_chain(&mut self) {
        if let Some((stage, anchor)) = self.normal_chain_fields() {
            *stage = 0;
            *anchor = None;
        }
        if let Some(owner) = self.owner_state_mut() {
            owner.reset_chain_effects();
        }
    }
    pub(crate) fn nitsa(&self) -> Result<&super::nitsa::State, String> {
        match self {
            Self::Nitsa(state) => Ok(state),
            _ => Err("expected Nitsa runtime state".into()),
        }
    }

    pub(crate) fn nitsa_mut(&mut self) -> Result<&mut super::nitsa::State, String> {
        match self {
            Self::Nitsa(state) => Ok(state),
            _ => Err("expected Nitsa runtime state".into()),
        }
    }
    pub(crate) fn exe(&self) -> Result<&super::exe::State, String> {
        match self {
            Self::Exe(state) => Ok(state),
            _ => Err("expected Exe runtime state".into()),
        }
    }

    pub(crate) fn exe_mut(&mut self) -> Result<&mut super::exe::State, String> {
        match self {
            Self::Exe(state) => Ok(state),
            _ => Err("expected Exe runtime state".into()),
        }
    }
    pub(crate) fn mint_mut(&mut self) -> Result<&mut super::mint::skill::State, String> {
        match self {
            Self::Mint(state) => Ok(state),
            _ => Err("Mint runtime extension unavailable".into()),
        }
    }
    pub(crate) fn sakiri_mut(&mut self) -> Result<&mut super::sakiri::awakenings::State, String> {
        match self {
            Self::Sakiri(state) => Ok(state),
            _ => Err("Sakiri runtime extension unavailable".into()),
        }
    }
    pub(crate) fn zero_mut(&mut self) -> Result<&mut super::zero::awakenings::State, String> {
        match self {
            Self::Zero(state) => Ok(state),
            _ => Err("Zero runtime extension unavailable".into()),
        }
    }
    pub(crate) fn iroi(&self) -> Result<&super::iroi::awakenings::State, String> {
        match self {
            Self::Iroi(state) => Ok(state),
            _ => Err("Iroi runtime extension unavailable".into()),
        }
    }
    pub(crate) fn iroi_mut(&mut self) -> Result<&mut super::iroi::awakenings::State, String> {
        match self {
            Self::Iroi(state) => Ok(state),
            _ => Err("Iroi runtime extension unavailable".into()),
        }
    }
    pub(crate) fn daffodil_mut(
        &mut self,
    ) -> Result<&mut super::daffodil::awakenings::State, String> {
        match self {
            Self::Daffodil(state) => Ok(state),
            _ => Err("Daffodil runtime extension unavailable".into()),
        }
    }
    pub(crate) fn nanally(&self) -> Result<&super::nanally::awakenings::State, String> {
        match self {
            Self::Nanally(state) => Ok(state),
            _ => Err("Nanally runtime extension unavailable".into()),
        }
    }
    pub(crate) fn nanally_mut(&mut self) -> Result<&mut super::nanally::awakenings::State, String> {
        match self {
            Self::Nanally(state) => Ok(state),
            _ => Err("Nanally runtime extension unavailable".into()),
        }
    }
    pub(crate) fn hotori_mut(&mut self) -> Result<&mut super::hotori::awakenings::State, String> {
        match self {
            Self::Hotori(state) => Ok(state),
            _ => Err("Hotori runtime extension unavailable".into()),
        }
    }
    pub(crate) fn edgar_mut(&mut self) -> Result<&mut super::edgar::awakenings::State, String> {
        match self {
            Self::Edgar(state) => Ok(state),
            _ => Err("Edgar runtime extension unavailable".into()),
        }
    }
    pub(crate) fn haniel_mut(&mut self) -> Result<&mut super::haniel::skill::State, String> {
        match self {
            Self::Haniel(state) => Ok(state),
            _ => Err("Haniel runtime extension unavailable".into()),
        }
    }
    pub(crate) fn fadia_mut(&mut self) -> Result<&mut super::fadia::skill::State, String> {
        match self {
            Self::Fadia(state) => Ok(state),
            _ => Err("Fadia runtime extension unavailable".into()),
        }
    }
    pub(crate) fn blackbird(&self) -> Result<&super::blackbird::skill::State, String> {
        match self {
            Self::Blackbird(state) => Ok(state),
            _ => Err("Blackbird runtime extension unavailable".into()),
        }
    }
    pub(crate) fn blackbird_mut(&mut self) -> Result<&mut super::blackbird::skill::State, String> {
        match self {
            Self::Blackbird(state) => Ok(state),
            _ => Err("Blackbird runtime extension unavailable".into()),
        }
    }
    pub(crate) fn skia_mut(&mut self) -> Result<&mut super::skia::skill::State, String> {
        match self {
            Self::Skia(state) => Ok(state),
            _ => Err("Skia runtime extension unavailable".into()),
        }
    }
    pub(crate) fn lacrimosa(&self) -> Result<&super::lacrimosa::skill::State, String> {
        match self {
            Self::Lacrimosa(state) => Ok(state),
            _ => Err("expected Lacrimosa runtime state".into()),
        }
    }
    pub(crate) fn lacrimosa_mut(&mut self) -> Result<&mut super::lacrimosa::skill::State, String> {
        match self {
            Self::Lacrimosa(state) => Ok(state),
            _ => Err("Lacrimosa runtime extension unavailable".into()),
        }
    }
    pub(crate) fn zankou(&self) -> Result<&super::zankou::state::State, String> {
        match self {
            Self::Zankou(state) => Ok(state),
            _ => Err("Zankou runtime extension unavailable".into()),
        }
    }
    pub(crate) fn zankou_mut(&mut self) -> Result<&mut super::zankou::state::State, String> {
        match self {
            Self::Zankou(state) => Ok(state),
            _ => Err("Zankou runtime extension unavailable".into()),
        }
    }
    pub(crate) fn hathor_mut(&mut self) -> Result<&mut super::hathor::awakenings::State, String> {
        match self {
            Self::Hathor(state) => Ok(state),
            _ => Err("Hathor runtime extension unavailable".into()),
        }
    }
    pub(crate) fn shinku(&self) -> Result<&super::shinku::awakenings::State, String> {
        match self {
            Self::Shinku(state) => Ok(state),
            _ => Err("Shinku runtime extension unavailable".into()),
        }
    }
    pub(crate) fn shinku_mut(&mut self) -> Result<&mut super::shinku::awakenings::State, String> {
        match self {
            Self::Shinku(state) => Ok(state),
            _ => Err("Shinku runtime extension unavailable".into()),
        }
    }
    pub(crate) fn baicang_mut(&mut self) -> Result<&mut super::baicang::awakenings::State, String> {
        match self {
            Self::Baicang(state) => Ok(state),
            _ => Err("Baicang runtime extension unavailable".into()),
        }
    }
    pub(crate) fn aurelia(&self) -> Result<&super::aurelia::awakenings::State, String> {
        match self {
            Self::Aurelia(state) => Ok(state),
            _ => Err("Aurelia runtime extension unavailable".into()),
        }
    }
    pub(crate) fn aurelia_mut(&mut self) -> Result<&mut super::aurelia::awakenings::State, String> {
        match self {
            Self::Aurelia(state) => Ok(state),
            _ => Err("Aurelia runtime extension unavailable".into()),
        }
    }
    pub(crate) fn chiz_mut(&mut self) -> Result<&mut super::chiz::awakenings::State, String> {
        match self {
            Self::Chiz(state) => Ok(state),
            _ => Err("Chiz runtime extension unavailable".into()),
        }
    }
    pub(crate) fn jiuyuan_mut(&mut self) -> Result<&mut super::jiuyuan::skill::State, String> {
        match self {
            Self::Jiuyuan(state) => Ok(state),
            _ => Err("Jiuyuan runtime extension unavailable".into()),
        }
    }
    pub(crate) fn chaos_mut(&mut self) -> Result<&mut super::chaos::skill::State, String> {
        match self {
            Self::Chaos(state) => Ok(state),
            _ => Err("Chaos runtime extension unavailable".into()),
        }
    }
    pub(crate) fn linko(&self) -> Result<&super::linko::awakenings::State, String> {
        match self {
            Self::Linko(state) => Ok(state),
            _ => Err("Linko runtime extension unavailable".into()),
        }
    }
    pub(crate) fn linko_mut(&mut self) -> Result<&mut super::linko::awakenings::State, String> {
        match self {
            Self::Linko(state) => Ok(state),
            _ => Err("Linko runtime extension unavailable".into()),
        }
    }
    pub(crate) fn adler_mut(&mut self) -> Result<&mut super::adler::awakenings::State, String> {
        match self {
            Self::Adler(state) => Ok(state),
            _ => Err("Adler runtime extension unavailable".into()),
        }
    }
    pub(crate) fn akane(&self) -> Result<&super::akane::skill::State, String> {
        match self {
            Self::Akane(state) => Ok(state),
            _ => Err("Akane runtime extension unavailable".into()),
        }
    }
    pub(crate) fn akane_mut(&mut self) -> Result<&mut super::akane::skill::State, String> {
        match self {
            Self::Akane(state) => Ok(state),
            _ => Err("Akane runtime extension unavailable".into()),
        }
    }
    pub(crate) fn elyms(&self) -> Result<&super::elyms::skill::State, String> {
        match self {
            Self::Elyms(state) => Ok(state),
            _ => Err("Elyms runtime extension unavailable".into()),
        }
    }
    pub(crate) fn elyms_mut(&mut self) -> Result<&mut super::elyms::skill::State, String> {
        match self {
            Self::Elyms(state) => Ok(state),
            _ => Err("Elyms runtime extension unavailable".into()),
        }
    }
}

impl RuntimeState {
    pub(crate) fn pause_owner_action(
        &mut self,
        owner: usize,
        start: u64,
        duration: u64,
    ) -> Result<(), String> {
        if let Some(state) = self.owner_state_mut() {
            state.before_action_pause(start, duration)?;
        }
        if let Some((_, Some(anchor_us))) = self.normal_chain_fields() {
            crate::simulation::timer_state::anchor(anchor_us, duration)?;
        }
        self.owner_state_mut().map_or(Ok(()), |state| {
            state.pause_owner_action(owner, start, duration)
        })
    }
}

pub(crate) type ResourceSummaries =
    std::collections::BTreeMap<String, ntesim_core::kernel::state::Pool>;
pub(crate) type FractionalSummaries =
    std::collections::BTreeMap<String, ntesim_core::kernel::state::ResourcePoolSummary>;

pub(super) fn write_exact_resource(
    out: &mut FractionalSummaries,
    key: &'static str,
    value: ntesim_core::kernel::state::ExactPoolSummary,
) {
    if out.len() == 1
        && let Some(ntesim_core::kernel::state::ResourcePoolSummary::Exact(current)) =
            out.get_mut(key)
    {
        if **current != value {
            *std::sync::Arc::make_mut(current) = value;
        }
    } else {
        write_resources(out, [(key, value.into())]);
    }
}

// A timeline reuses the same scratch maps for each actor. Update the
// existing nodes on the common path and replace all keys on a shape change.
pub(super) fn write_resources<T, const N: usize>(
    out: &mut std::collections::BTreeMap<String, T>,
    fields: [(&'static str, T); N],
) {
    if out.len() == N && fields.iter().all(|(name, _)| out.contains_key(*name)) {
        for (name, value) in fields {
            *out.get_mut(name).expect("checked resource key") = value;
        }
    } else {
        *out =
            std::collections::BTreeMap::from(fields.map(|(name, value)| (name.to_owned(), value)));
    }
}

/// Hooks that only need the owner's typed state, never another actor or the queue.
pub(crate) trait OwnerState {
    fn energy(&self) -> Option<&dyn crate::runtime_api::OwnerEnergy> {
        None
    }
    fn suppresses_charge(&self, _now: u64) -> bool {
        false
    }
    fn normal_stage(&self, _now: u64) -> Option<usize> {
        None
    }
    /// Next absolute transition visible to a Normal guard. World deadlines
    /// can only be projected while that clock is advancing.
    fn normal_recheck(&self, _now: u64, _advancing_world_us: Option<u64>) -> Option<u64> {
        None
    }
    /// Montage clock carrying contact pauses into a newly committed cinematic.
    fn cinematic_clock(&self) -> Option<&ntesim_core::kernel::timing::HitlagTracker> {
        None
    }
    fn reset_chain_effects(&mut self) {}
    fn advance_skill_marker(&mut self, _skill: super::redirect_swap::ContinuingSkill<'_>) {}
    fn pause_owner_timers(
        &mut self,
        _from: u64,
        _delta: u64,
        _world: bool,
        _object: bool,
    ) -> Result<(), String> {
        Ok(())
    }
    fn pause_special_mode(
        &mut self,
        _owner: usize,
        _from: u64,
        _end: u64,
        _clock: &ntesim_core::kernel::timing::RuntimeModeClock,
    ) -> Result<(), String> {
        Ok(())
    }
    fn pause_owner_action(
        &mut self,
        _owner: usize,
        _start: u64,
        _duration: u64,
    ) -> Result<(), String> {
        Ok(())
    }
    fn before_action_pause(&mut self, _start: u64, _delta: u64) -> Result<(), String> {
        Ok(())
    }
    fn expire_bud_copy(&mut self, _id: u64) {}
    fn keeps_buds_running(&self, _now: u64) -> bool {
        false
    }
    fn blossom_buds(&self) -> Option<crate::registry::BlossomBudPolicy> {
        None
    }
    fn resources(&self, out: &mut ResourceSummaries) {
        out.clear();
    }
    fn exact_resource(&self) -> Option<(&'static str, &ntesim_core::kernel::state::ExactPool)> {
        None
    }
    fn fractional_resources(
        &self,
        _now_us: u64,
        out: &mut FractionalSummaries,
    ) -> Result<(), String> {
        if let Some((name, pool)) = self.exact_resource() {
            write_exact_resource(out, name, pool.summary()?);
        } else {
            out.clear();
        }
        Ok(())
    }
    /// During a World-timed suspension, deployment includes the remaining
    /// suspension and the object's unspent lifetime.
    fn deployment_suspended(&self, _now: u64) -> bool {
        false
    }
    fn deployment(&self, _now: u64) -> Option<(&'static str, u64)> {
        None
    }
}
