//! Run-only equipment: two slots with distinct stat hooks and build affinities.
use crate::game::{PassiveKind, Stats, WeaponKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum ItemRarity {
    Common = 0,
    Rare = 1,
    Epic = 2,
    Legendary = 3,
}
impl ItemRarity {
    pub fn from_tier(tier: u8) -> Self {
        match tier {
            1 => Self::Rare,
            2 => Self::Epic,
            3.. => Self::Legendary,
            _ => Self::Common,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Common => "Обычный",
            Self::Rare => "Редкий",
            Self::Epic => "Эпический",
            Self::Legendary => "Легендарный",
        }
    }
    pub fn multiplier(self) -> f32 {
        match self {
            Self::Common => 1.0,
            Self::Rare => 1.25,
            Self::Epic => 1.6,
            Self::Legendary => 2.1,
        }
    }
    pub fn roll(luck: f32, roll: f32) -> Self {
        let luck_bonus = ((luck - 1.0).max(0.0) * 0.035).min(0.12);
        let legendary = 0.015 + luck_bonus * 0.18;
        let epic = 0.085 + luck_bonus * 0.35;
        let rare = 0.28 + luck_bonus * 0.55;
        if roll < legendary {
            Self::Legendary
        } else if roll < legendary + epic {
            Self::Epic
        } else if roll < legendary + epic + rare {
            Self::Rare
        } else {
            Self::Common
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GearKind {
    WarDrum,
    AegisCoil,
    PhaseBoots,
    PrismLens,
    ChronoSpindle,
    GreedEngine,
    CrystalCore,
    StormHarness,
    TemporalOrb,
    BastionPlate,
    VoidRing,
    ThunderGauntlet,
    FrostMantle,
    ObsidianGreaves,
    AetherCrown,
    CrimsonCloak,
    RunicShield,
    GaleGreaves,
    StarlightPendant,
    VenomBracers,
    AstralAstrolabe,
    IronPauldrons,
    SunfireBelt,
    ShadowHood,
    ArcaneCodex,
    TitanGauntlets,
    DawnBlade,
    DuskAegis,
    MagmaGauntlets,
    GlacierHelm,
    TempestBoots,
    VoidAmulet,
    GoldenCrown,
    BloodRing,
    EmeraldCloak,
    SapphireOrb,
    IronVambraces,
    ZephyrCloak,
    ChronoRing,
    SolarPauldrons,
    AbyssalHelm,
    RunicBelt,
    SparkGreaves,
    VenomMask,
    MagnetGloves,
    StarlightMantle,
    TitanChestplate,
    PhoenixPendant,
    ShadowBoots,
    ArcaneOrb,
    ObsidianHelm,
    FrostAmulet,
    ThunderBelt,
    AetherSash,
    SolarRing,
    AstralCrown,
    SolarisBladeG2,
    SolarisAegisG2,
    SolarisHelmG2,
    SolarisGreavesG2,
    SolarisGauntletG2,
    SolarisCloakG2,
    SolarisMantleG2,
    SolarisSignetG2,
    SolarisBeltG2,
    SolarisBracerG2,
    SolarisPlateG2,
    SolarisBootsG2,
    SolarisVambraceG2,
    SolarisCircletG2,
    SolarisPendantG2,
    VoidbornBladeG2,
    VoidbornAegisG2,
    VoidbornHelmG2,
    VoidbornGreavesG2,
    VoidbornGauntletG2,
    VoidbornCloakG2,
    VoidbornMantleG2,
    VoidbornSignetG2,
    VoidbornBeltG2,
    VoidbornBracerG2,
    VoidbornPlateG2,
    VoidbornBootsG2,
    VoidbornVambraceG2,
    VoidbornCircletG2,
    VoidbornPendantG2,
    ChronoBladeG2,
    ChronoAegisG2,
    ChronoHelmG2,
    ChronoGreavesG2,
    ChronoGauntletG2,
    ChronoCloakG2,
    ChronoMantleG2,
    ChronoSignetG2,
    ChronoBeltG2,
    ChronoBracerG2,
    ChronoPlateG2,
    ChronoBootsG2,
    ChronoVambraceG2,
    ChronoCircletG2,
    ChronoPendantG2,
    StormBladeG2,
    StormAegisG2,
    StormHelmG2,
    StormGreavesG2,
    StormGauntletG2,
    StormCloakG2,
    StormMantleG2,
    StormSignetG2,
    StormBeltG2,
    StormBracerG2,
    StormPlateG2,
    StormBootsG2,
    StormVambraceG2,
    StormCircletG2,
    StormPendantG2,
    FrostBladeG2,
    FrostAegisG2,
    FrostHelmG2,
    FrostGreavesG2,
    FrostGauntletG2,
    FrostCloakG2,
    FrostMantleG2,
    FrostSignetG2,
    FrostBeltG2,
    FrostBracerG2,
    FrostPlateG2,
    FrostBootsG2,
    FrostVambraceG2,
    FrostCircletG2,
    FrostPendantG2,
    EmberBladeG2,
    EmberAegisG2,
    EmberHelmG2,
    EmberGreavesG2,
    EmberGauntletG2,
    EmberCloakG2,
    EmberMantleG2,
    EmberSignetG2,
    EmberBeltG2,
    EmberBracerG2,
    EmberPlateG2,
    EmberBootsG2,
    EmberVambraceG2,
    EmberCircletG2,
    EmberPendantG2,
    VerdantBladeG2,
    VerdantAegisG2,
    VerdantHelmG2,
    VerdantGreavesG2,
    VerdantGauntletG2,
    VerdantCloakG2,
    VerdantMantleG2,
    VerdantSignetG2,
    VerdantBeltG2,
    VerdantBracerG2,
    VerdantPlateG2,
    VerdantBootsG2,
    VerdantVambraceG2,
    VerdantCircletG2,
    VerdantPendantG2,
    ObsidianBladeG2,
    ObsidianAegisG2,
    ObsidianHelmG2,
    ObsidianGreavesG2,
    ObsidianGauntletG2,
    ObsidianCloakG2,
    ObsidianMantleG2,
    ObsidianSignetG2,
    ObsidianBeltG2,
    ObsidianBracerG2,
    ObsidianPlateG2,
    ObsidianBootsG2,
    ObsidianVambraceG2,
    ObsidianCircletG2,
    ObsidianPendantG2,
    AstralBladeG2,
    AstralAegisG2,
    AstralHelmG2,
    AstralGreavesG2,
    AstralGauntletG2,
    AstralCloakG2,
    AstralMantleG2,
    AstralSignetG2,
    AstralBeltG2,
    AstralBracerG2,
    AstralPlateG2,
    AstralBootsG2,
    AstralVambraceG2,
    AstralCircletG2,
    AstralPendantG2,
    AetherBladeG2,
    AetherAegisG2,
    AetherHelmG2,
    AetherGreavesG2,
    AetherGauntletG2,
    AetherCloakG2,
    AetherMantleG2,
    AetherSignetG2,
    AetherBeltG2,
    AetherBracerG2,
    AetherPlateG2,
    AetherBootsG2,
    AetherVambraceG2,
    AetherCircletG2,
    AetherPendantG2,
    AbyssalBladeG2,
    AbyssalAegisG2,
    AbyssalHelmG2,
    AbyssalGreavesG2,
    AbyssalGauntletG2,
    AbyssalCloakG2,
    AbyssalMantleG2,
    AbyssalSignetG2,
    AbyssalBeltG2,
    AbyssalBracerG2,
    AbyssalPlateG2,
    AbyssalBootsG2,
    AbyssalVambraceG2,
    AbyssalCircletG2,
    AbyssalPendantG2,
    RadiantBladeG2,
    RadiantAegisG2,
    RadiantHelmG2,
    RadiantGreavesG2,
    RadiantGauntletG2,
    RadiantCloakG2,
    RadiantMantleG2,
    RadiantSignetG2,
    RadiantBeltG2,
    RadiantBracerG2,
    RadiantPlateG2,
    RadiantBootsG2,
    RadiantVambraceG2,
    RadiantCircletG2,
    RadiantPendantG2,
    RunicBladeG2,
    RunicAegisG2,
    RunicHelmG2,
    RunicGreavesG2,
    RunicGauntletG2,
    RunicCloakG2,
    RunicMantleG2,
    RunicSignetG2,
    RunicBeltG2,
    RunicBracerG2,
    RunicPlateG2,
    RunicBootsG2,
    RunicVambraceG2,
    RunicCircletG2,
    RunicPendantG2,
    PrimalBladeG2,
    PrimalAegisG2,
    PrimalHelmG2,
    PrimalGreavesG2,
    PrimalGauntletG2,
    PrimalCloakG2,
    PrimalMantleG2,
    PrimalSignetG2,
    PrimalBeltG2,
    PrimalBracerG2,
    PrimalPlateG2,
    PrimalBootsG2,
    PrimalVambraceG2,
    PrimalCircletG2,
    PrimalPendantG2,
    ApexBladeG2,
    ApexAegisG2,
    ApexHelmG2,
    ApexGreavesG2,
    ApexGauntletG2,
    ApexCloakG2,
    ApexMantleG2,
    ApexSignetG2,
    ApexBeltG2,
    ApexBracerG2,
    ApexPlateG2,
    ApexBootsG2,
    ApexVambraceG2,
    ApexCircletG2,
    ApexPendantG2,
    CrimsonBladeG2,
    CrimsonAegisG2,
    CrimsonHelmG2,
    CrimsonGreavesG2,
    CrimsonGauntletG2,
    CrimsonCloakG2,
    CrimsonMantleG2,
    CrimsonSignetG2,
    CrimsonBeltG2,
    CrimsonBracerG2,
    CrimsonPlateG2,
    CrimsonBootsG2,
    CrimsonVambraceG2,
    CrimsonCircletG2,
    CrimsonPendantG2,
    LunarBladeG2,
    LunarAegisG2,
    LunarHelmG2,
    LunarGreavesG2,
    LunarGauntletG2,
    LunarCloakG2,
    LunarMantleG2,
    LunarSignetG2,
    LunarBeltG2,
    LunarBracerG2,
    LunarPlateG2,
    LunarBootsG2,
    LunarVambraceG2,
    LunarCircletG2,
    LunarPendantG2,
    SpectralBladeG2,
    SpectralAegisG2,
    SpectralHelmG2,
    SpectralGreavesG2,
    SpectralGauntletG2,
    SpectralCloakG2,
    SpectralMantleG2,
    SpectralSignetG2,
    SpectralBeltG2,
    SpectralBracerG2,
    SpectralPlateG2,
    SpectralBootsG2,
    SpectralVambraceG2,
    SpectralCircletG2,
    SpectralPendantG2,
    TitanBladeG2,
    TitanAegisG2,
    TitanHelmG2,
    TitanGreavesG2,
    TitanGauntletG2,
    TitanCloakG2,
    TitanMantleG2,
    TitanSignetG2,
    TitanBeltG2,
    TitanBracerG2,
    TitanPlateG2,
    TitanBootsG2,
    TitanVambraceG2,
    TitanCircletG2,
    TitanPendantG2,
    NexusBladeG2,
    NexusAegisG2,
    NexusHelmG2,
    NexusGreavesG2,
    NexusGauntletG2,
    NexusCloakG2,
    NexusMantleG2,
    NexusSignetG2,
    NexusBeltG2,
    NexusBracerG2,
    NexusPlateG2,
    NexusBootsG2,
    NexusVambraceG2,
    NexusCircletG2,
    NexusPendantG2,
}

impl GearKind {
    pub const ALL: [Self; 356] = [
        Self::WarDrum,
        Self::AegisCoil,
        Self::PhaseBoots,
        Self::PrismLens,
        Self::ChronoSpindle,
        Self::GreedEngine,
        Self::CrystalCore,
        Self::StormHarness,
        Self::TemporalOrb,
        Self::BastionPlate,
        Self::VoidRing,
        Self::ThunderGauntlet,
        Self::FrostMantle,
        Self::ObsidianGreaves,
        Self::AetherCrown,
        Self::CrimsonCloak,
        Self::RunicShield,
        Self::GaleGreaves,
        Self::StarlightPendant,
        Self::VenomBracers,
        Self::AstralAstrolabe,
        Self::IronPauldrons,
        Self::SunfireBelt,
        Self::ShadowHood,
        Self::ArcaneCodex,
        Self::TitanGauntlets,
        Self::DawnBlade,
        Self::DuskAegis,
        Self::MagmaGauntlets,
        Self::GlacierHelm,
        Self::TempestBoots,
        Self::VoidAmulet,
        Self::GoldenCrown,
        Self::BloodRing,
        Self::EmeraldCloak,
        Self::SapphireOrb,
        Self::IronVambraces,
        Self::ZephyrCloak,
        Self::ChronoRing,
        Self::SolarPauldrons,
        Self::AbyssalHelm,
        Self::RunicBelt,
        Self::SparkGreaves,
        Self::VenomMask,
        Self::MagnetGloves,
        Self::StarlightMantle,
        Self::TitanChestplate,
        Self::PhoenixPendant,
        Self::ShadowBoots,
        Self::ArcaneOrb,
        Self::ObsidianHelm,
        Self::FrostAmulet,
        Self::ThunderBelt,
        Self::AetherSash,
        Self::SolarRing,
        Self::AstralCrown,
        Self::SolarisBladeG2,
        Self::SolarisAegisG2,
        Self::SolarisHelmG2,
        Self::SolarisGreavesG2,
        Self::SolarisGauntletG2,
        Self::SolarisCloakG2,
        Self::SolarisMantleG2,
        Self::SolarisSignetG2,
        Self::SolarisBeltG2,
        Self::SolarisBracerG2,
        Self::SolarisPlateG2,
        Self::SolarisBootsG2,
        Self::SolarisVambraceG2,
        Self::SolarisCircletG2,
        Self::SolarisPendantG2,
        Self::VoidbornBladeG2,
        Self::VoidbornAegisG2,
        Self::VoidbornHelmG2,
        Self::VoidbornGreavesG2,
        Self::VoidbornGauntletG2,
        Self::VoidbornCloakG2,
        Self::VoidbornMantleG2,
        Self::VoidbornSignetG2,
        Self::VoidbornBeltG2,
        Self::VoidbornBracerG2,
        Self::VoidbornPlateG2,
        Self::VoidbornBootsG2,
        Self::VoidbornVambraceG2,
        Self::VoidbornCircletG2,
        Self::VoidbornPendantG2,
        Self::ChronoBladeG2,
        Self::ChronoAegisG2,
        Self::ChronoHelmG2,
        Self::ChronoGreavesG2,
        Self::ChronoGauntletG2,
        Self::ChronoCloakG2,
        Self::ChronoMantleG2,
        Self::ChronoSignetG2,
        Self::ChronoBeltG2,
        Self::ChronoBracerG2,
        Self::ChronoPlateG2,
        Self::ChronoBootsG2,
        Self::ChronoVambraceG2,
        Self::ChronoCircletG2,
        Self::ChronoPendantG2,
        Self::StormBladeG2,
        Self::StormAegisG2,
        Self::StormHelmG2,
        Self::StormGreavesG2,
        Self::StormGauntletG2,
        Self::StormCloakG2,
        Self::StormMantleG2,
        Self::StormSignetG2,
        Self::StormBeltG2,
        Self::StormBracerG2,
        Self::StormPlateG2,
        Self::StormBootsG2,
        Self::StormVambraceG2,
        Self::StormCircletG2,
        Self::StormPendantG2,
        Self::FrostBladeG2,
        Self::FrostAegisG2,
        Self::FrostHelmG2,
        Self::FrostGreavesG2,
        Self::FrostGauntletG2,
        Self::FrostCloakG2,
        Self::FrostMantleG2,
        Self::FrostSignetG2,
        Self::FrostBeltG2,
        Self::FrostBracerG2,
        Self::FrostPlateG2,
        Self::FrostBootsG2,
        Self::FrostVambraceG2,
        Self::FrostCircletG2,
        Self::FrostPendantG2,
        Self::EmberBladeG2,
        Self::EmberAegisG2,
        Self::EmberHelmG2,
        Self::EmberGreavesG2,
        Self::EmberGauntletG2,
        Self::EmberCloakG2,
        Self::EmberMantleG2,
        Self::EmberSignetG2,
        Self::EmberBeltG2,
        Self::EmberBracerG2,
        Self::EmberPlateG2,
        Self::EmberBootsG2,
        Self::EmberVambraceG2,
        Self::EmberCircletG2,
        Self::EmberPendantG2,
        Self::VerdantBladeG2,
        Self::VerdantAegisG2,
        Self::VerdantHelmG2,
        Self::VerdantGreavesG2,
        Self::VerdantGauntletG2,
        Self::VerdantCloakG2,
        Self::VerdantMantleG2,
        Self::VerdantSignetG2,
        Self::VerdantBeltG2,
        Self::VerdantBracerG2,
        Self::VerdantPlateG2,
        Self::VerdantBootsG2,
        Self::VerdantVambraceG2,
        Self::VerdantCircletG2,
        Self::VerdantPendantG2,
        Self::ObsidianBladeG2,
        Self::ObsidianAegisG2,
        Self::ObsidianHelmG2,
        Self::ObsidianGreavesG2,
        Self::ObsidianGauntletG2,
        Self::ObsidianCloakG2,
        Self::ObsidianMantleG2,
        Self::ObsidianSignetG2,
        Self::ObsidianBeltG2,
        Self::ObsidianBracerG2,
        Self::ObsidianPlateG2,
        Self::ObsidianBootsG2,
        Self::ObsidianVambraceG2,
        Self::ObsidianCircletG2,
        Self::ObsidianPendantG2,
        Self::AstralBladeG2,
        Self::AstralAegisG2,
        Self::AstralHelmG2,
        Self::AstralGreavesG2,
        Self::AstralGauntletG2,
        Self::AstralCloakG2,
        Self::AstralMantleG2,
        Self::AstralSignetG2,
        Self::AstralBeltG2,
        Self::AstralBracerG2,
        Self::AstralPlateG2,
        Self::AstralBootsG2,
        Self::AstralVambraceG2,
        Self::AstralCircletG2,
        Self::AstralPendantG2,
        Self::AetherBladeG2,
        Self::AetherAegisG2,
        Self::AetherHelmG2,
        Self::AetherGreavesG2,
        Self::AetherGauntletG2,
        Self::AetherCloakG2,
        Self::AetherMantleG2,
        Self::AetherSignetG2,
        Self::AetherBeltG2,
        Self::AetherBracerG2,
        Self::AetherPlateG2,
        Self::AetherBootsG2,
        Self::AetherVambraceG2,
        Self::AetherCircletG2,
        Self::AetherPendantG2,
        Self::AbyssalBladeG2,
        Self::AbyssalAegisG2,
        Self::AbyssalHelmG2,
        Self::AbyssalGreavesG2,
        Self::AbyssalGauntletG2,
        Self::AbyssalCloakG2,
        Self::AbyssalMantleG2,
        Self::AbyssalSignetG2,
        Self::AbyssalBeltG2,
        Self::AbyssalBracerG2,
        Self::AbyssalPlateG2,
        Self::AbyssalBootsG2,
        Self::AbyssalVambraceG2,
        Self::AbyssalCircletG2,
        Self::AbyssalPendantG2,
        Self::RadiantBladeG2,
        Self::RadiantAegisG2,
        Self::RadiantHelmG2,
        Self::RadiantGreavesG2,
        Self::RadiantGauntletG2,
        Self::RadiantCloakG2,
        Self::RadiantMantleG2,
        Self::RadiantSignetG2,
        Self::RadiantBeltG2,
        Self::RadiantBracerG2,
        Self::RadiantPlateG2,
        Self::RadiantBootsG2,
        Self::RadiantVambraceG2,
        Self::RadiantCircletG2,
        Self::RadiantPendantG2,
        Self::RunicBladeG2,
        Self::RunicAegisG2,
        Self::RunicHelmG2,
        Self::RunicGreavesG2,
        Self::RunicGauntletG2,
        Self::RunicCloakG2,
        Self::RunicMantleG2,
        Self::RunicSignetG2,
        Self::RunicBeltG2,
        Self::RunicBracerG2,
        Self::RunicPlateG2,
        Self::RunicBootsG2,
        Self::RunicVambraceG2,
        Self::RunicCircletG2,
        Self::RunicPendantG2,
        Self::PrimalBladeG2,
        Self::PrimalAegisG2,
        Self::PrimalHelmG2,
        Self::PrimalGreavesG2,
        Self::PrimalGauntletG2,
        Self::PrimalCloakG2,
        Self::PrimalMantleG2,
        Self::PrimalSignetG2,
        Self::PrimalBeltG2,
        Self::PrimalBracerG2,
        Self::PrimalPlateG2,
        Self::PrimalBootsG2,
        Self::PrimalVambraceG2,
        Self::PrimalCircletG2,
        Self::PrimalPendantG2,
        Self::ApexBladeG2,
        Self::ApexAegisG2,
        Self::ApexHelmG2,
        Self::ApexGreavesG2,
        Self::ApexGauntletG2,
        Self::ApexCloakG2,
        Self::ApexMantleG2,
        Self::ApexSignetG2,
        Self::ApexBeltG2,
        Self::ApexBracerG2,
        Self::ApexPlateG2,
        Self::ApexBootsG2,
        Self::ApexVambraceG2,
        Self::ApexCircletG2,
        Self::ApexPendantG2,
        Self::CrimsonBladeG2,
        Self::CrimsonAegisG2,
        Self::CrimsonHelmG2,
        Self::CrimsonGreavesG2,
        Self::CrimsonGauntletG2,
        Self::CrimsonCloakG2,
        Self::CrimsonMantleG2,
        Self::CrimsonSignetG2,
        Self::CrimsonBeltG2,
        Self::CrimsonBracerG2,
        Self::CrimsonPlateG2,
        Self::CrimsonBootsG2,
        Self::CrimsonVambraceG2,
        Self::CrimsonCircletG2,
        Self::CrimsonPendantG2,
        Self::LunarBladeG2,
        Self::LunarAegisG2,
        Self::LunarHelmG2,
        Self::LunarGreavesG2,
        Self::LunarGauntletG2,
        Self::LunarCloakG2,
        Self::LunarMantleG2,
        Self::LunarSignetG2,
        Self::LunarBeltG2,
        Self::LunarBracerG2,
        Self::LunarPlateG2,
        Self::LunarBootsG2,
        Self::LunarVambraceG2,
        Self::LunarCircletG2,
        Self::LunarPendantG2,
        Self::SpectralBladeG2,
        Self::SpectralAegisG2,
        Self::SpectralHelmG2,
        Self::SpectralGreavesG2,
        Self::SpectralGauntletG2,
        Self::SpectralCloakG2,
        Self::SpectralMantleG2,
        Self::SpectralSignetG2,
        Self::SpectralBeltG2,
        Self::SpectralBracerG2,
        Self::SpectralPlateG2,
        Self::SpectralBootsG2,
        Self::SpectralVambraceG2,
        Self::SpectralCircletG2,
        Self::SpectralPendantG2,
        Self::TitanBladeG2,
        Self::TitanAegisG2,
        Self::TitanHelmG2,
        Self::TitanGreavesG2,
        Self::TitanGauntletG2,
        Self::TitanCloakG2,
        Self::TitanMantleG2,
        Self::TitanSignetG2,
        Self::TitanBeltG2,
        Self::TitanBracerG2,
        Self::TitanPlateG2,
        Self::TitanBootsG2,
        Self::TitanVambraceG2,
        Self::TitanCircletG2,
        Self::TitanPendantG2,
        Self::NexusBladeG2,
        Self::NexusAegisG2,
        Self::NexusHelmG2,
        Self::NexusGreavesG2,
        Self::NexusGauntletG2,
        Self::NexusCloakG2,
        Self::NexusMantleG2,
        Self::NexusSignetG2,
        Self::NexusBeltG2,
        Self::NexusBracerG2,
        Self::NexusPlateG2,
        Self::NexusBootsG2,
        Self::NexusVambraceG2,
        Self::NexusCircletG2,
        Self::NexusPendantG2,
    ];
    pub const MAX_SLOTS: usize = 2;
    pub fn name(self) -> &'static str {
        match self {
            Self::WarDrum => "Боевой барабан",
            Self::AegisCoil => "Катушка эгиды",
            Self::PhaseBoots => "Фазовые сапоги",
            Self::PrismLens => "Призматическая линза",
            Self::ChronoSpindle => "Хроно-веретено",
            Self::GreedEngine => "Двигатель наживы",
            Self::CrystalCore => "Кристальное ядро",
            Self::StormHarness => "Грозовая перевязь",
            Self::TemporalOrb => "Сфера времени",
            Self::BastionPlate => "Пластина бастиона",
            Self::VoidRing => "Кольцо пустоты",
            Self::ThunderGauntlet => "Грозовая перчатка",
            Self::FrostMantle => "Ледяная мантия",
            Self::ObsidianGreaves => "Обсидиановые поножи",
            Self::AetherCrown => "Корона эфира",
            Self::CrimsonCloak => "Багровый плащ",
            Self::RunicShield => "Рунический щит",
            Self::GaleGreaves => "Поножи шквала",
            Self::StarlightPendant => "Кулон звёзд",
            Self::VenomBracers => "Ядовитые наручи",
            Self::AstralAstrolabe => "Астральная астролябия",
            Self::IronPauldrons => "Железные наплечники",
            Self::SunfireBelt => "Пояс солнечного огня",
            Self::ShadowHood => "Капюшон теней",
            Self::ArcaneCodex => "Тайный кодекс",
            Self::TitanGauntlets => "Перчатки титана",
            Self::DawnBlade => "Клинок рассвета",
            Self::DuskAegis => "Эгида заката",
            Self::MagmaGauntlets => "Перчатки магмы",
            Self::GlacierHelm => "Шлем ледника",
            Self::TempestBoots => "Сапоги бури",
            Self::VoidAmulet => "Амулет пустоты",
            Self::GoldenCrown => "Золотая корона",
            Self::BloodRing => "Кровавое кольцо",
            Self::EmeraldCloak => "Изумрудный плащ",
            Self::SapphireOrb => "Сапфировая сфера",
            Self::IronVambraces => "Железные наручи",
            Self::ZephyrCloak => "Плащ зефира",
            Self::ChronoRing => "Кольцо времени",
            Self::SolarPauldrons => "Солнечные наплечники",
            Self::AbyssalHelm => "Шлем бездны",
            Self::RunicBelt => "Рунический пояс",
            Self::SparkGreaves => "Искровые поножи",
            Self::VenomMask => "Ядовитая маска",
            Self::MagnetGloves => "Магнитные перчатки",
            Self::StarlightMantle => "Звёздная мантия",
            Self::TitanChestplate => "Кираса титана",
            Self::PhoenixPendant => "Кулон феникса",
            Self::ShadowBoots => "Сапоги тени",
            Self::ArcaneOrb => "Сфера арканы",
            Self::ObsidianHelm => "Обсидиановый шлем",
            Self::FrostAmulet => "Ледяной амулет",
            Self::ThunderBelt => "Грозовой пояс",
            Self::AetherSash => "Пояс эфира",
            Self::SolarRing => "Солнечное кольцо",
            Self::AstralCrown => "Астральная корона",
            Self::SolarisBladeG2 => "Солярис клинок",
            Self::SolarisAegisG2 => "Солярис эгида",
            Self::SolarisHelmG2 => "Солярис шлем",
            Self::SolarisGreavesG2 => "Солярис поножи",
            Self::SolarisGauntletG2 => "Солярис перчатка",
            Self::SolarisCloakG2 => "Солярис плащ",
            Self::SolarisMantleG2 => "Солярис мантия",
            Self::SolarisSignetG2 => "Солярис перстень",
            Self::SolarisBeltG2 => "Солярис пояс",
            Self::SolarisBracerG2 => "Солярис наруч",
            Self::SolarisPlateG2 => "Солярис кираса",
            Self::SolarisBootsG2 => "Солярис сапоги",
            Self::SolarisVambraceG2 => "Солярис нарукавник",
            Self::SolarisCircletG2 => "Солярис диадема",
            Self::SolarisPendantG2 => "Солярис кулон",
            Self::VoidbornBladeG2 => "Пустотный клинок",
            Self::VoidbornAegisG2 => "Пустотный эгида",
            Self::VoidbornHelmG2 => "Пустотный шлем",
            Self::VoidbornGreavesG2 => "Пустотный поножи",
            Self::VoidbornGauntletG2 => "Пустотный перчатка",
            Self::VoidbornCloakG2 => "Пустотный плащ",
            Self::VoidbornMantleG2 => "Пустотный мантия",
            Self::VoidbornSignetG2 => "Пустотный перстень",
            Self::VoidbornBeltG2 => "Пустотный пояс",
            Self::VoidbornBracerG2 => "Пустотный наруч",
            Self::VoidbornPlateG2 => "Пустотный кираса",
            Self::VoidbornBootsG2 => "Пустотный сапоги",
            Self::VoidbornVambraceG2 => "Пустотный нарукавник",
            Self::VoidbornCircletG2 => "Пустотный диадема",
            Self::VoidbornPendantG2 => "Пустотный кулон",
            Self::ChronoBladeG2 => "Хроно клинок",
            Self::ChronoAegisG2 => "Хроно эгида",
            Self::ChronoHelmG2 => "Хроно шлем",
            Self::ChronoGreavesG2 => "Хроно поножи",
            Self::ChronoGauntletG2 => "Хроно перчатка",
            Self::ChronoCloakG2 => "Хроно плащ",
            Self::ChronoMantleG2 => "Хроно мантия",
            Self::ChronoSignetG2 => "Хроно перстень",
            Self::ChronoBeltG2 => "Хроно пояс",
            Self::ChronoBracerG2 => "Хроно наруч",
            Self::ChronoPlateG2 => "Хроно кираса",
            Self::ChronoBootsG2 => "Хроно сапоги",
            Self::ChronoVambraceG2 => "Хроно нарукавник",
            Self::ChronoCircletG2 => "Хроно диадема",
            Self::ChronoPendantG2 => "Хроно кулон",
            Self::StormBladeG2 => "Грозовой клинок",
            Self::StormAegisG2 => "Грозовой эгида",
            Self::StormHelmG2 => "Грозовой шлем",
            Self::StormGreavesG2 => "Грозовой поножи",
            Self::StormGauntletG2 => "Грозовой перчатка",
            Self::StormCloakG2 => "Грозовой плащ",
            Self::StormMantleG2 => "Грозовой мантия",
            Self::StormSignetG2 => "Грозовой перстень",
            Self::StormBeltG2 => "Грозовой пояс",
            Self::StormBracerG2 => "Грозовой наруч",
            Self::StormPlateG2 => "Грозовой кираса",
            Self::StormBootsG2 => "Грозовой сапоги",
            Self::StormVambraceG2 => "Грозовой нарукавник",
            Self::StormCircletG2 => "Грозовой диадема",
            Self::StormPendantG2 => "Грозовой кулон",
            Self::FrostBladeG2 => "Ледяной клинок",
            Self::FrostAegisG2 => "Ледяной эгида",
            Self::FrostHelmG2 => "Ледяной шлем",
            Self::FrostGreavesG2 => "Ледяной поножи",
            Self::FrostGauntletG2 => "Ледяной перчатка",
            Self::FrostCloakG2 => "Ледяной плащ",
            Self::FrostMantleG2 => "Ледяной мантия",
            Self::FrostSignetG2 => "Ледяной перстень",
            Self::FrostBeltG2 => "Ледяной пояс",
            Self::FrostBracerG2 => "Ледяной наруч",
            Self::FrostPlateG2 => "Ледяной кираса",
            Self::FrostBootsG2 => "Ледяной сапоги",
            Self::FrostVambraceG2 => "Ледяной нарукавник",
            Self::FrostCircletG2 => "Ледяной диадема",
            Self::FrostPendantG2 => "Ледяной кулон",
            Self::EmberBladeG2 => "Пылающий клинок",
            Self::EmberAegisG2 => "Пылающий эгида",
            Self::EmberHelmG2 => "Пылающий шлем",
            Self::EmberGreavesG2 => "Пылающий поножи",
            Self::EmberGauntletG2 => "Пылающий перчатка",
            Self::EmberCloakG2 => "Пылающий плащ",
            Self::EmberMantleG2 => "Пылающий мантия",
            Self::EmberSignetG2 => "Пылающий перстень",
            Self::EmberBeltG2 => "Пылающий пояс",
            Self::EmberBracerG2 => "Пылающий наруч",
            Self::EmberPlateG2 => "Пылающий кираса",
            Self::EmberBootsG2 => "Пылающий сапоги",
            Self::EmberVambraceG2 => "Пылающий нарукавник",
            Self::EmberCircletG2 => "Пылающий диадема",
            Self::EmberPendantG2 => "Пылающий кулон",
            Self::VerdantBladeG2 => "Изумрудный клинок",
            Self::VerdantAegisG2 => "Изумрудный эгида",
            Self::VerdantHelmG2 => "Изумрудный шлем",
            Self::VerdantGreavesG2 => "Изумрудный поножи",
            Self::VerdantGauntletG2 => "Изумрудный перчатка",
            Self::VerdantCloakG2 => "Изумрудный плащ",
            Self::VerdantMantleG2 => "Изумрудный мантия",
            Self::VerdantSignetG2 => "Изумрудный перстень",
            Self::VerdantBeltG2 => "Изумрудный пояс",
            Self::VerdantBracerG2 => "Изумрудный наруч",
            Self::VerdantPlateG2 => "Изумрудный кираса",
            Self::VerdantBootsG2 => "Изумрудный сапоги",
            Self::VerdantVambraceG2 => "Изумрудный нарукавник",
            Self::VerdantCircletG2 => "Изумрудный диадема",
            Self::VerdantPendantG2 => "Изумрудный кулон",
            Self::ObsidianBladeG2 => "Обсидиановый клинок",
            Self::ObsidianAegisG2 => "Обсидиановый эгида",
            Self::ObsidianHelmG2 => "Обсидиановый шлем",
            Self::ObsidianGreavesG2 => "Обсидиановый поножи",
            Self::ObsidianGauntletG2 => "Обсидиановый перчатка",
            Self::ObsidianCloakG2 => "Обсидиановый плащ",
            Self::ObsidianMantleG2 => "Обсидиановый мантия",
            Self::ObsidianSignetG2 => "Обсидиановый перстень",
            Self::ObsidianBeltG2 => "Обсидиановый пояс",
            Self::ObsidianBracerG2 => "Обсидиановый наруч",
            Self::ObsidianPlateG2 => "Обсидиановый кираса",
            Self::ObsidianBootsG2 => "Обсидиановый сапоги",
            Self::ObsidianVambraceG2 => "Обсидиановый нарукавник",
            Self::ObsidianCircletG2 => "Обсидиановый диадема",
            Self::ObsidianPendantG2 => "Обсидиановый кулон",
            Self::AstralBladeG2 => "Астральный клинок",
            Self::AstralAegisG2 => "Астральный эгида",
            Self::AstralHelmG2 => "Астральный шлем",
            Self::AstralGreavesG2 => "Астральный поножи",
            Self::AstralGauntletG2 => "Астральный перчатка",
            Self::AstralCloakG2 => "Астральный плащ",
            Self::AstralMantleG2 => "Астральный мантия",
            Self::AstralSignetG2 => "Астральный перстень",
            Self::AstralBeltG2 => "Астральный пояс",
            Self::AstralBracerG2 => "Астральный наруч",
            Self::AstralPlateG2 => "Астральный кираса",
            Self::AstralBootsG2 => "Астральный сапоги",
            Self::AstralVambraceG2 => "Астральный нарукавник",
            Self::AstralCircletG2 => "Астральный диадема",
            Self::AstralPendantG2 => "Астральный кулон",
            Self::AetherBladeG2 => "Эфирный клинок",
            Self::AetherAegisG2 => "Эфирный эгида",
            Self::AetherHelmG2 => "Эфирный шлем",
            Self::AetherGreavesG2 => "Эфирный поножи",
            Self::AetherGauntletG2 => "Эфирный перчатка",
            Self::AetherCloakG2 => "Эфирный плащ",
            Self::AetherMantleG2 => "Эфирный мантия",
            Self::AetherSignetG2 => "Эфирный перстень",
            Self::AetherBeltG2 => "Эфирный пояс",
            Self::AetherBracerG2 => "Эфирный наруч",
            Self::AetherPlateG2 => "Эфирный кираса",
            Self::AetherBootsG2 => "Эфирный сапоги",
            Self::AetherVambraceG2 => "Эфирный нарукавник",
            Self::AetherCircletG2 => "Эфирный диадема",
            Self::AetherPendantG2 => "Эфирный кулон",
            Self::AbyssalBladeG2 => "Бездны клинок",
            Self::AbyssalAegisG2 => "Бездны эгида",
            Self::AbyssalHelmG2 => "Бездны шлем",
            Self::AbyssalGreavesG2 => "Бездны поножи",
            Self::AbyssalGauntletG2 => "Бездны перчатка",
            Self::AbyssalCloakG2 => "Бездны плащ",
            Self::AbyssalMantleG2 => "Бездны мантия",
            Self::AbyssalSignetG2 => "Бездны перстень",
            Self::AbyssalBeltG2 => "Бездны пояс",
            Self::AbyssalBracerG2 => "Бездны наруч",
            Self::AbyssalPlateG2 => "Бездны кираса",
            Self::AbyssalBootsG2 => "Бездны сапоги",
            Self::AbyssalVambraceG2 => "Бездны нарукавник",
            Self::AbyssalCircletG2 => "Бездны диадема",
            Self::AbyssalPendantG2 => "Бездны кулон",
            Self::RadiantBladeG2 => "Лучистый клинок",
            Self::RadiantAegisG2 => "Лучистый эгида",
            Self::RadiantHelmG2 => "Лучистый шлем",
            Self::RadiantGreavesG2 => "Лучистый поножи",
            Self::RadiantGauntletG2 => "Лучистый перчатка",
            Self::RadiantCloakG2 => "Лучистый плащ",
            Self::RadiantMantleG2 => "Лучистый мантия",
            Self::RadiantSignetG2 => "Лучистый перстень",
            Self::RadiantBeltG2 => "Лучистый пояс",
            Self::RadiantBracerG2 => "Лучистый наруч",
            Self::RadiantPlateG2 => "Лучистый кираса",
            Self::RadiantBootsG2 => "Лучистый сапоги",
            Self::RadiantVambraceG2 => "Лучистый нарукавник",
            Self::RadiantCircletG2 => "Лучистый диадема",
            Self::RadiantPendantG2 => "Лучистый кулон",
            Self::RunicBladeG2 => "Рунический клинок",
            Self::RunicAegisG2 => "Рунический эгида",
            Self::RunicHelmG2 => "Рунический шлем",
            Self::RunicGreavesG2 => "Рунический поножи",
            Self::RunicGauntletG2 => "Рунический перчатка",
            Self::RunicCloakG2 => "Рунический плащ",
            Self::RunicMantleG2 => "Рунический мантия",
            Self::RunicSignetG2 => "Рунический перстень",
            Self::RunicBeltG2 => "Рунический пояс",
            Self::RunicBracerG2 => "Рунический наруч",
            Self::RunicPlateG2 => "Рунический кираса",
            Self::RunicBootsG2 => "Рунический сапоги",
            Self::RunicVambraceG2 => "Рунический нарукавник",
            Self::RunicCircletG2 => "Рунический диадема",
            Self::RunicPendantG2 => "Рунический кулон",
            Self::PrimalBladeG2 => "Первородный клинок",
            Self::PrimalAegisG2 => "Первородный эгида",
            Self::PrimalHelmG2 => "Первородный шлем",
            Self::PrimalGreavesG2 => "Первородный поножи",
            Self::PrimalGauntletG2 => "Первородный перчатка",
            Self::PrimalCloakG2 => "Первородный плащ",
            Self::PrimalMantleG2 => "Первородный мантия",
            Self::PrimalSignetG2 => "Первородный перстень",
            Self::PrimalBeltG2 => "Первородный пояс",
            Self::PrimalBracerG2 => "Первородный наруч",
            Self::PrimalPlateG2 => "Первородный кираса",
            Self::PrimalBootsG2 => "Первородный сапоги",
            Self::PrimalVambraceG2 => "Первородный нарукавник",
            Self::PrimalCircletG2 => "Первородный диадема",
            Self::PrimalPendantG2 => "Первородный кулон",
            Self::ApexBladeG2 => "Вершинный клинок",
            Self::ApexAegisG2 => "Вершинный эгида",
            Self::ApexHelmG2 => "Вершинный шлем",
            Self::ApexGreavesG2 => "Вершинный поножи",
            Self::ApexGauntletG2 => "Вершинный перчатка",
            Self::ApexCloakG2 => "Вершинный плащ",
            Self::ApexMantleG2 => "Вершинный мантия",
            Self::ApexSignetG2 => "Вершинный перстень",
            Self::ApexBeltG2 => "Вершинный пояс",
            Self::ApexBracerG2 => "Вершинный наруч",
            Self::ApexPlateG2 => "Вершинный кираса",
            Self::ApexBootsG2 => "Вершинный сапоги",
            Self::ApexVambraceG2 => "Вершинный нарукавник",
            Self::ApexCircletG2 => "Вершинный диадема",
            Self::ApexPendantG2 => "Вершинный кулон",
            Self::CrimsonBladeG2 => "Багровый клинок",
            Self::CrimsonAegisG2 => "Багровый эгида",
            Self::CrimsonHelmG2 => "Багровый шлем",
            Self::CrimsonGreavesG2 => "Багровый поножи",
            Self::CrimsonGauntletG2 => "Багровый перчатка",
            Self::CrimsonCloakG2 => "Багровый плащ",
            Self::CrimsonMantleG2 => "Багровый мантия",
            Self::CrimsonSignetG2 => "Багровый перстень",
            Self::CrimsonBeltG2 => "Багровый пояс",
            Self::CrimsonBracerG2 => "Багровый наруч",
            Self::CrimsonPlateG2 => "Багровый кираса",
            Self::CrimsonBootsG2 => "Багровый сапоги",
            Self::CrimsonVambraceG2 => "Багровый нарукавник",
            Self::CrimsonCircletG2 => "Багровый диадема",
            Self::CrimsonPendantG2 => "Багровый кулон",
            Self::LunarBladeG2 => "Лунный клинок",
            Self::LunarAegisG2 => "Лунный эгида",
            Self::LunarHelmG2 => "Лунный шлем",
            Self::LunarGreavesG2 => "Лунный поножи",
            Self::LunarGauntletG2 => "Лунный перчатка",
            Self::LunarCloakG2 => "Лунный плащ",
            Self::LunarMantleG2 => "Лунный мантия",
            Self::LunarSignetG2 => "Лунный перстень",
            Self::LunarBeltG2 => "Лунный пояс",
            Self::LunarBracerG2 => "Лунный наруч",
            Self::LunarPlateG2 => "Лунный кираса",
            Self::LunarBootsG2 => "Лунный сапоги",
            Self::LunarVambraceG2 => "Лунный нарукавник",
            Self::LunarCircletG2 => "Лунный диадема",
            Self::LunarPendantG2 => "Лунный кулон",
            Self::SpectralBladeG2 => "Призрачный клинок",
            Self::SpectralAegisG2 => "Призрачный эгида",
            Self::SpectralHelmG2 => "Призрачный шлем",
            Self::SpectralGreavesG2 => "Призрачный поножи",
            Self::SpectralGauntletG2 => "Призрачный перчатка",
            Self::SpectralCloakG2 => "Призрачный плащ",
            Self::SpectralMantleG2 => "Призрачный мантия",
            Self::SpectralSignetG2 => "Призрачный перстень",
            Self::SpectralBeltG2 => "Призрачный пояс",
            Self::SpectralBracerG2 => "Призрачный наруч",
            Self::SpectralPlateG2 => "Призрачный кираса",
            Self::SpectralBootsG2 => "Призрачный сапоги",
            Self::SpectralVambraceG2 => "Призрачный нарукавник",
            Self::SpectralCircletG2 => "Призрачный диадема",
            Self::SpectralPendantG2 => "Призрачный кулон",
            Self::TitanBladeG2 => "Титанический клинок",
            Self::TitanAegisG2 => "Титанический эгида",
            Self::TitanHelmG2 => "Титанический шлем",
            Self::TitanGreavesG2 => "Титанический поножи",
            Self::TitanGauntletG2 => "Титанический перчатка",
            Self::TitanCloakG2 => "Титанический плащ",
            Self::TitanMantleG2 => "Титанический мантия",
            Self::TitanSignetG2 => "Титанический перстень",
            Self::TitanBeltG2 => "Титанический пояс",
            Self::TitanBracerG2 => "Титанический наруч",
            Self::TitanPlateG2 => "Титанический кираса",
            Self::TitanBootsG2 => "Титанический сапоги",
            Self::TitanVambraceG2 => "Титанический нарукавник",
            Self::TitanCircletG2 => "Титанический диадема",
            Self::TitanPendantG2 => "Титанический кулон",
            Self::NexusBladeG2 => "Нексусный клинок",
            Self::NexusAegisG2 => "Нексусный эгида",
            Self::NexusHelmG2 => "Нексусный шлем",
            Self::NexusGreavesG2 => "Нексусный поножи",
            Self::NexusGauntletG2 => "Нексусный перчатка",
            Self::NexusCloakG2 => "Нексусный плащ",
            Self::NexusMantleG2 => "Нексусный мантия",
            Self::NexusSignetG2 => "Нексусный перстень",
            Self::NexusBeltG2 => "Нексусный пояс",
            Self::NexusBracerG2 => "Нексусный наруч",
            Self::NexusPlateG2 => "Нексусный кираса",
            Self::NexusBootsG2 => "Нексусный сапоги",
            Self::NexusVambraceG2 => "Нексусный нарукавник",
            Self::NexusCircletG2 => "Нексусный диадема",
            Self::NexusPendantG2 => "Нексусный кулон",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::WarDrum => "+8% мощи; дробовик и бумеранг получают резонанс",
            Self::AegisCoil => "+1 броня и +10 максимального HP; орбиты и аура усиливают защиту",
            Self::PhaseBoots => "+22 скорости; ножи и бумеранг ускоряют темп",
            Self::PrismLens => "+10% площади и +4% крит. шанса; точное оружие получает крит-бонус",
            Self::ChronoSpindle => {
                "-6% перезарядки; молния с удачей получает дополнительный импульс"
            }
            Self::GreedEngine => "+14% жадности и +6% удачи; магнит усиливает добычу",
            Self::CrystalCore => "+10% площади и +5% крит. шанса; орбиты и аура шире",
            Self::StormHarness => "-7% перезарядки и +12 скорости; молния и пистолет быстрее",
            Self::TemporalOrb => "-5% перезарядки и +8% площади; усиливает бумеранг",
            Self::BastionPlate => "+1,2 брони и +14 максимального HP; усиливает ауру",
            Self::VoidRing => "+12% площади и +6% мощи; усиливает мины",
            Self::ThunderGauntlet => "+8% крит. шанса и -4% перезарядки; усиливает молнию",
            Self::FrostMantle => "+1,0 брони и +0,4 HP/с; усиливает орбиты",
            Self::ObsidianGreaves => "+18 скорости и +8% мощи; усиливает дробовик",
            Self::AetherCrown => "+10% площади и -4% перезарядки",
            Self::CrimsonCloak => "+10% мощи и +0,4 HP/с",
            Self::RunicShield => "+1,5 брони и +12 макс. HP",
            Self::GaleGreaves => "+20 скорости и +5% крита",
            Self::StarlightPendant => "+12% удачи и +15% магнита",
            Self::VenomBracers => "+8% крита и +6% мощи",
            Self::AstralAstrolabe => "-5% перезарядки и +10% удачи",
            Self::IronPauldrons => "+1,8 брони и +16 макс. HP",
            Self::SunfireBelt => "+12% мощи и +8% площади",
            Self::ShadowHood => "+16 скорости и +6% крита",
            Self::ArcaneCodex => "-6% перезарядки и +10% площади",
            Self::TitanGauntlets => "+10% мощи и +1,0 броня",
            Self::DawnBlade => "+10% мощи и +5% крита",
            Self::DuskAegis => "+1,5 брони и +12 макс. HP",
            Self::MagmaGauntlets => "+12% мощи и +8% площади",
            Self::GlacierHelm => "+1,8 брони и +0,4 HP/с",
            Self::TempestBoots => "+22 скорости и -4% перезарядки",
            Self::VoidAmulet => "+14% площади и +8% удачи",
            Self::GoldenCrown => "+18% жадности и +10% удачи",
            Self::BloodRing => "+8% крита и +8% мощи",
            Self::EmeraldCloak => "+0,7 HP/с и +20% магнита",
            Self::SapphireOrb => "-5% перезарядки и +10% площади",
            Self::IronVambraces => "+1,6 брони и +16 макс. HP",
            Self::ZephyrCloak => "+24 скорости и +6% крита",
            Self::ChronoRing => "-7% перезарядки и +8% удачи",
            Self::SolarPauldrons => "+12% мощи и +12% жадности",
            Self::AbyssalHelm => "+14% площади и +7% крита",
            Self::RunicBelt => "+1,5 брони и +0,5 HP/с",
            Self::SparkGreaves => "+18 скорости и -5% перезарядки",
            Self::VenomMask => "+10% мощи и +7% крита",
            Self::MagnetGloves => "+30% магнита и +10% жадности",
            Self::StarlightMantle => "+12% удачи и +8% крита",
            Self::TitanChestplate => "+2,0 брони и +24 макс. HP",
            Self::PhoenixPendant => "+0,8 HP/с и +8% мощи",
            Self::ShadowBoots => "+20 скорости и +8% крита",
            Self::ArcaneOrb => "-6% перезарядки и +0,5 HP/с",
            Self::ObsidianHelm => "+12% мощи и +1,2 брони",
            Self::FrostAmulet => "+14% площади и +1,2 брони",
            Self::ThunderBelt => "-6% перезарядки и +10% мощи",
            Self::AetherSash => "+12% площади и +12% удачи",
            Self::SolarRing => "+20% жадности и +8% мощи",
            Self::AstralCrown => "+22 макс. HP и -5% перезарядки",
            Self::SolarisBladeG2 => "+9% мощи и +5% крита",
            Self::SolarisAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::SolarisHelmG2 => "+15 скорости и -4% перезарядки",
            Self::SolarisGreavesG2 => "+11% площади и +10% удачи",
            Self::SolarisGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::SolarisCloakG2 => "+9% мощи и +5% крита",
            Self::SolarisMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::SolarisSignetG2 => "+15 скорости и -4% перезарядки",
            Self::SolarisBeltG2 => "+11% площади и +10% удачи",
            Self::SolarisBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::SolarisPlateG2 => "+9% мощи и +5% крита",
            Self::SolarisBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::SolarisVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::SolarisCircletG2 => "+11% площади и +10% удачи",
            Self::SolarisPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::VoidbornBladeG2 => "+9% мощи и +5% крита",
            Self::VoidbornAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::VoidbornHelmG2 => "+15 скорости и -4% перезарядки",
            Self::VoidbornGreavesG2 => "+11% площади и +10% удачи",
            Self::VoidbornGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::VoidbornCloakG2 => "+9% мощи и +5% крита",
            Self::VoidbornMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::VoidbornSignetG2 => "+15 скорости и -4% перезарядки",
            Self::VoidbornBeltG2 => "+11% площади и +10% удачи",
            Self::VoidbornBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::VoidbornPlateG2 => "+9% мощи и +5% крита",
            Self::VoidbornBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::VoidbornVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::VoidbornCircletG2 => "+11% площади и +10% удачи",
            Self::VoidbornPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::ChronoBladeG2 => "+9% мощи и +5% крита",
            Self::ChronoAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::ChronoHelmG2 => "+15 скорости и -4% перезарядки",
            Self::ChronoGreavesG2 => "+11% площади и +10% удачи",
            Self::ChronoGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::ChronoCloakG2 => "+9% мощи и +5% крита",
            Self::ChronoMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::ChronoSignetG2 => "+15 скорости и -4% перезарядки",
            Self::ChronoBeltG2 => "+11% площади и +10% удачи",
            Self::ChronoBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::ChronoPlateG2 => "+9% мощи и +5% крита",
            Self::ChronoBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::ChronoVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::ChronoCircletG2 => "+11% площади и +10% удачи",
            Self::ChronoPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::StormBladeG2 => "+9% мощи и +5% крита",
            Self::StormAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::StormHelmG2 => "+15 скорости и -4% перезарядки",
            Self::StormGreavesG2 => "+11% площади и +10% удачи",
            Self::StormGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::StormCloakG2 => "+9% мощи и +5% крита",
            Self::StormMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::StormSignetG2 => "+15 скорости и -4% перезарядки",
            Self::StormBeltG2 => "+11% площади и +10% удачи",
            Self::StormBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::StormPlateG2 => "+9% мощи и +5% крита",
            Self::StormBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::StormVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::StormCircletG2 => "+11% площади и +10% удачи",
            Self::StormPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::FrostBladeG2 => "+9% мощи и +5% крита",
            Self::FrostAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::FrostHelmG2 => "+15 скорости и -4% перезарядки",
            Self::FrostGreavesG2 => "+11% площади и +10% удачи",
            Self::FrostGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::FrostCloakG2 => "+9% мощи и +5% крита",
            Self::FrostMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::FrostSignetG2 => "+15 скорости и -4% перезарядки",
            Self::FrostBeltG2 => "+11% площади и +10% удачи",
            Self::FrostBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::FrostPlateG2 => "+9% мощи и +5% крита",
            Self::FrostBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::FrostVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::FrostCircletG2 => "+11% площади и +10% удачи",
            Self::FrostPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::EmberBladeG2 => "+9% мощи и +5% крита",
            Self::EmberAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::EmberHelmG2 => "+15 скорости и -4% перезарядки",
            Self::EmberGreavesG2 => "+11% площади и +10% удачи",
            Self::EmberGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::EmberCloakG2 => "+9% мощи и +5% крита",
            Self::EmberMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::EmberSignetG2 => "+15 скорости и -4% перезарядки",
            Self::EmberBeltG2 => "+11% площади и +10% удачи",
            Self::EmberBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::EmberPlateG2 => "+9% мощи и +5% крита",
            Self::EmberBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::EmberVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::EmberCircletG2 => "+11% площади и +10% удачи",
            Self::EmberPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::VerdantBladeG2 => "+9% мощи и +5% крита",
            Self::VerdantAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::VerdantHelmG2 => "+15 скорости и -4% перезарядки",
            Self::VerdantGreavesG2 => "+11% площади и +10% удачи",
            Self::VerdantGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::VerdantCloakG2 => "+9% мощи и +5% крита",
            Self::VerdantMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::VerdantSignetG2 => "+15 скорости и -4% перезарядки",
            Self::VerdantBeltG2 => "+11% площади и +10% удачи",
            Self::VerdantBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::VerdantPlateG2 => "+9% мощи и +5% крита",
            Self::VerdantBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::VerdantVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::VerdantCircletG2 => "+11% площади и +10% удачи",
            Self::VerdantPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::ObsidianBladeG2 => "+9% мощи и +5% крита",
            Self::ObsidianAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::ObsidianHelmG2 => "+15 скорости и -4% перезарядки",
            Self::ObsidianGreavesG2 => "+11% площади и +10% удачи",
            Self::ObsidianGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::ObsidianCloakG2 => "+9% мощи и +5% крита",
            Self::ObsidianMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::ObsidianSignetG2 => "+15 скорости и -4% перезарядки",
            Self::ObsidianBeltG2 => "+11% площади и +10% удачи",
            Self::ObsidianBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::ObsidianPlateG2 => "+9% мощи и +5% крита",
            Self::ObsidianBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::ObsidianVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::ObsidianCircletG2 => "+11% площади и +10% удачи",
            Self::ObsidianPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::AstralBladeG2 => "+9% мощи и +5% крита",
            Self::AstralAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::AstralHelmG2 => "+15 скорости и -4% перезарядки",
            Self::AstralGreavesG2 => "+11% площади и +10% удачи",
            Self::AstralGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::AstralCloakG2 => "+9% мощи и +5% крита",
            Self::AstralMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::AstralSignetG2 => "+15 скорости и -4% перезарядки",
            Self::AstralBeltG2 => "+11% площади и +10% удачи",
            Self::AstralBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::AstralPlateG2 => "+9% мощи и +5% крита",
            Self::AstralBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::AstralVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::AstralCircletG2 => "+11% площади и +10% удачи",
            Self::AstralPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::AetherBladeG2 => "+9% мощи и +5% крита",
            Self::AetherAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::AetherHelmG2 => "+15 скорости и -4% перезарядки",
            Self::AetherGreavesG2 => "+11% площади и +10% удачи",
            Self::AetherGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::AetherCloakG2 => "+9% мощи и +5% крита",
            Self::AetherMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::AetherSignetG2 => "+15 скорости и -4% перезарядки",
            Self::AetherBeltG2 => "+11% площади и +10% удачи",
            Self::AetherBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::AetherPlateG2 => "+9% мощи и +5% крита",
            Self::AetherBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::AetherVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::AetherCircletG2 => "+11% площади и +10% удачи",
            Self::AetherPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::AbyssalBladeG2 => "+9% мощи и +5% крита",
            Self::AbyssalAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::AbyssalHelmG2 => "+15 скорости и -4% перезарядки",
            Self::AbyssalGreavesG2 => "+11% площади и +10% удачи",
            Self::AbyssalGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::AbyssalCloakG2 => "+9% мощи и +5% крита",
            Self::AbyssalMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::AbyssalSignetG2 => "+15 скорости и -4% перезарядки",
            Self::AbyssalBeltG2 => "+11% площади и +10% удачи",
            Self::AbyssalBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::AbyssalPlateG2 => "+9% мощи и +5% крита",
            Self::AbyssalBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::AbyssalVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::AbyssalCircletG2 => "+11% площади и +10% удачи",
            Self::AbyssalPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::RadiantBladeG2 => "+9% мощи и +5% крита",
            Self::RadiantAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::RadiantHelmG2 => "+15 скорости и -4% перезарядки",
            Self::RadiantGreavesG2 => "+11% площади и +10% удачи",
            Self::RadiantGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::RadiantCloakG2 => "+9% мощи и +5% крита",
            Self::RadiantMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::RadiantSignetG2 => "+15 скорости и -4% перезарядки",
            Self::RadiantBeltG2 => "+11% площади и +10% удачи",
            Self::RadiantBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::RadiantPlateG2 => "+9% мощи и +5% крита",
            Self::RadiantBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::RadiantVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::RadiantCircletG2 => "+11% площади и +10% удачи",
            Self::RadiantPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::RunicBladeG2 => "+9% мощи и +5% крита",
            Self::RunicAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::RunicHelmG2 => "+15 скорости и -4% перезарядки",
            Self::RunicGreavesG2 => "+11% площади и +10% удачи",
            Self::RunicGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::RunicCloakG2 => "+9% мощи и +5% крита",
            Self::RunicMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::RunicSignetG2 => "+15 скорости и -4% перезарядки",
            Self::RunicBeltG2 => "+11% площади и +10% удачи",
            Self::RunicBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::RunicPlateG2 => "+9% мощи и +5% крита",
            Self::RunicBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::RunicVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::RunicCircletG2 => "+11% площади и +10% удачи",
            Self::RunicPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::PrimalBladeG2 => "+9% мощи и +5% крита",
            Self::PrimalAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::PrimalHelmG2 => "+15 скорости и -4% перезарядки",
            Self::PrimalGreavesG2 => "+11% площади и +10% удачи",
            Self::PrimalGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::PrimalCloakG2 => "+9% мощи и +5% крита",
            Self::PrimalMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::PrimalSignetG2 => "+15 скорости и -4% перезарядки",
            Self::PrimalBeltG2 => "+11% площади и +10% удачи",
            Self::PrimalBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::PrimalPlateG2 => "+9% мощи и +5% крита",
            Self::PrimalBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::PrimalVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::PrimalCircletG2 => "+11% площади и +10% удачи",
            Self::PrimalPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::ApexBladeG2 => "+9% мощи и +5% крита",
            Self::ApexAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::ApexHelmG2 => "+15 скорости и -4% перезарядки",
            Self::ApexGreavesG2 => "+11% площади и +10% удачи",
            Self::ApexGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::ApexCloakG2 => "+9% мощи и +5% крита",
            Self::ApexMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::ApexSignetG2 => "+15 скорости и -4% перезарядки",
            Self::ApexBeltG2 => "+11% площади и +10% удачи",
            Self::ApexBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::ApexPlateG2 => "+9% мощи и +5% крита",
            Self::ApexBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::ApexVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::ApexCircletG2 => "+11% площади и +10% удачи",
            Self::ApexPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::CrimsonBladeG2 => "+9% мощи и +5% крита",
            Self::CrimsonAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::CrimsonHelmG2 => "+15 скорости и -4% перезарядки",
            Self::CrimsonGreavesG2 => "+11% площади и +10% удачи",
            Self::CrimsonGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::CrimsonCloakG2 => "+9% мощи и +5% крита",
            Self::CrimsonMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::CrimsonSignetG2 => "+15 скорости и -4% перезарядки",
            Self::CrimsonBeltG2 => "+11% площади и +10% удачи",
            Self::CrimsonBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::CrimsonPlateG2 => "+9% мощи и +5% крита",
            Self::CrimsonBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::CrimsonVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::CrimsonCircletG2 => "+11% площади и +10% удачи",
            Self::CrimsonPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::LunarBladeG2 => "+9% мощи и +5% крита",
            Self::LunarAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::LunarHelmG2 => "+15 скорости и -4% перезарядки",
            Self::LunarGreavesG2 => "+11% площади и +10% удачи",
            Self::LunarGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::LunarCloakG2 => "+9% мощи и +5% крита",
            Self::LunarMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::LunarSignetG2 => "+15 скорости и -4% перезарядки",
            Self::LunarBeltG2 => "+11% площади и +10% удачи",
            Self::LunarBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::LunarPlateG2 => "+9% мощи и +5% крита",
            Self::LunarBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::LunarVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::LunarCircletG2 => "+11% площади и +10% удачи",
            Self::LunarPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::SpectralBladeG2 => "+9% мощи и +5% крита",
            Self::SpectralAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::SpectralHelmG2 => "+15 скорости и -4% перезарядки",
            Self::SpectralGreavesG2 => "+11% площади и +10% удачи",
            Self::SpectralGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::SpectralCloakG2 => "+9% мощи и +5% крита",
            Self::SpectralMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::SpectralSignetG2 => "+15 скорости и -4% перезарядки",
            Self::SpectralBeltG2 => "+11% площади и +10% удачи",
            Self::SpectralBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::SpectralPlateG2 => "+9% мощи и +5% крита",
            Self::SpectralBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::SpectralVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::SpectralCircletG2 => "+11% площади и +10% удачи",
            Self::SpectralPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::TitanBladeG2 => "+9% мощи и +5% крита",
            Self::TitanAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::TitanHelmG2 => "+15 скорости и -4% перезарядки",
            Self::TitanGreavesG2 => "+11% площади и +10% удачи",
            Self::TitanGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::TitanCloakG2 => "+9% мощи и +5% крита",
            Self::TitanMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::TitanSignetG2 => "+15 скорости и -4% перезарядки",
            Self::TitanBeltG2 => "+11% площади и +10% удачи",
            Self::TitanBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::TitanPlateG2 => "+9% мощи и +5% крита",
            Self::TitanBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::TitanVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::TitanCircletG2 => "+11% площади и +10% удачи",
            Self::TitanPendantG2 => "+16% жадности и +0,7 HP/с",
            Self::NexusBladeG2 => "+9% мощи и +5% крита",
            Self::NexusAegisG2 => "+16 макс. HP и +1,1 брони",
            Self::NexusHelmG2 => "+15 скорости и -4% перезарядки",
            Self::NexusGreavesG2 => "+11% площади и +10% удачи",
            Self::NexusGauntletG2 => "+16% жадности и +0,7 HP/с",
            Self::NexusCloakG2 => "+9% мощи и +5% крита",
            Self::NexusMantleG2 => "+16 макс. HP и +1,1 брони",
            Self::NexusSignetG2 => "+15 скорости и -4% перезарядки",
            Self::NexusBeltG2 => "+11% площади и +10% удачи",
            Self::NexusBracerG2 => "+16% жадности и +0,7 HP/с",
            Self::NexusPlateG2 => "+9% мощи и +5% крита",
            Self::NexusBootsG2 => "+16 макс. HP и +1,1 брони",
            Self::NexusVambraceG2 => "+15 скорости и -4% перезарядки",
            Self::NexusCircletG2 => "+11% площади и +10% удачи",
            Self::NexusPendantG2 => "+16% жадности и +0,7 HP/с",
        }
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|item| *item == self).unwrap_or(0)
    }
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::WarDrum => stats.might += 0.08,
            Self::AegisCoil => {
                stats.armor += 1.0;
                stats.max_hp += 10.0;
            }
            Self::PhaseBoots => stats.move_speed += 22.0,
            Self::PrismLens => {
                stats.area += 0.10;
                stats.crit_chance += 0.04;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06).max(0.45),
            Self::GreedEngine => {
                stats.greed += 0.14;
                stats.luck += 0.06;
            }
            Self::CrystalCore => {
                stats.area += 0.10;
                stats.crit_chance += 0.05;
            }
            Self::StormHarness => {
                stats.cooldown = (stats.cooldown - 0.07).max(0.42);
                stats.move_speed += 12.0;
            }
            Self::TemporalOrb => {
                stats.cooldown = (stats.cooldown - 0.05).max(0.42);
                stats.area += 0.08;
            }
            Self::BastionPlate => {
                stats.armor += 1.2;
                stats.max_hp += 14.0;
            }
            Self::VoidRing => {
                stats.area += 0.12;
                stats.might += 0.06;
            }
            Self::ThunderGauntlet => {
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
            }
            Self::FrostMantle => {
                stats.armor += 1.0;
                stats.regen += 0.4;
            }
            Self::ObsidianGreaves => {
                stats.move_speed += 18.0;
                stats.might += 0.08;
            }
            Self::AetherCrown => {
                let m = 1.0_f32;
                stats.area += 0.10 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonCloak => {
                let m = 1.0_f32;
                stats.might += 0.10 * m;
                stats.regen += 0.4 * m;
            }
            Self::RunicShield => {
                let m = 1.0_f32;
                stats.armor += 1.5 * m;
                stats.max_hp += 12.0 * m;
            }
            Self::GaleGreaves => {
                let m = 1.0_f32;
                stats.move_speed += 20.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StarlightPendant => {
                let m = 1.0_f32;
                stats.luck += 0.12 * m;
                stats.magnet += 0.15 * m;
            }
            Self::VenomBracers => {
                let m = 1.0_f32;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
                stats.might += 0.06 * m;
            }
            Self::AstralAstrolabe => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
                stats.luck += 0.10 * m;
            }
            Self::IronPauldrons => {
                let m = 1.0_f32;
                stats.armor += 1.8 * m;
                stats.max_hp += 16.0 * m;
            }
            Self::SunfireBelt => {
                let m = 1.0_f32;
                stats.might += 0.12 * m;
                stats.area += 0.08 * m;
            }
            Self::ShadowHood => {
                let m = 1.0_f32;
                stats.move_speed += 16.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.06 * m).min(0.75);
            }
            Self::ArcaneCodex => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.area += 0.10 * m;
            }
            Self::TitanGauntlets => {
                let m = 1.0_f32;
                stats.might += 0.10 * m;
                stats.armor += 1.0 * m;
            }
            Self::DawnBlade => {
                let m = 1.0_f32;
                stats.might += 0.10 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::DuskAegis => {
                let m = 1.0_f32;
                stats.armor += 1.5 * m;
                stats.max_hp += 12.0 * m;
            }
            Self::MagmaGauntlets => {
                let m = 1.0_f32;
                stats.might += 0.12 * m;
                stats.area += 0.08 * m;
            }
            Self::GlacierHelm => {
                let m = 1.0_f32;
                stats.armor += 1.8 * m;
                stats.regen += 0.4 * m;
            }
            Self::TempestBoots => {
                let m = 1.0_f32;
                stats.move_speed += 22.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidAmulet => {
                let m = 1.0_f32;
                stats.area += 0.14 * m;
                stats.luck += 0.08 * m;
            }
            Self::GoldenCrown => {
                let m = 1.0_f32;
                stats.greed += 0.18 * m;
                stats.luck += 0.10 * m;
            }
            Self::BloodRing => {
                let m = 1.0_f32;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
                stats.might += 0.08 * m;
            }
            Self::EmeraldCloak => {
                let m = 1.0_f32;
                stats.regen += 0.7 * m;
                stats.magnet += 0.20 * m;
            }
            Self::SapphireOrb => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
                stats.area += 0.10 * m;
            }
            Self::IronVambraces => {
                let m = 1.0_f32;
                stats.armor += 1.6 * m;
                stats.max_hp += 16.0 * m;
            }
            Self::ZephyrCloak => {
                let m = 1.0_f32;
                stats.move_speed += 24.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.06 * m).min(0.75);
            }
            Self::ChronoRing => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.07 * m).max(0.40);
                stats.luck += 0.08 * m;
            }
            Self::SolarPauldrons => {
                let m = 1.0_f32;
                stats.might += 0.12 * m;
                stats.greed += 0.12 * m;
            }
            Self::AbyssalHelm => {
                let m = 1.0_f32;
                stats.area += 0.14 * m;
                stats.crit_chance = (stats.crit_chance + 0.07 * m).min(0.75);
            }
            Self::RunicBelt => {
                let m = 1.0_f32;
                stats.armor += 1.5 * m;
                stats.regen += 0.5 * m;
            }
            Self::SparkGreaves => {
                let m = 1.0_f32;
                stats.move_speed += 18.0 * m;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
            }
            Self::VenomMask => {
                let m = 1.0_f32;
                stats.might += 0.10 * m;
                stats.crit_chance = (stats.crit_chance + 0.07 * m).min(0.75);
            }
            Self::MagnetGloves => {
                let m = 1.0_f32;
                stats.magnet += 0.30 * m;
                stats.greed += 0.10 * m;
            }
            Self::StarlightMantle => {
                let m = 1.0_f32;
                stats.luck += 0.12 * m;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
            }
            Self::TitanChestplate => {
                let m = 1.0_f32;
                stats.armor += 2.0 * m;
                stats.max_hp += 24.0 * m;
            }
            Self::PhoenixPendant => {
                let m = 1.0_f32;
                stats.regen += 0.8 * m;
                stats.might += 0.08 * m;
            }
            Self::ShadowBoots => {
                let m = 1.0_f32;
                stats.move_speed += 20.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
            }
            Self::ArcaneOrb => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.regen += 0.5 * m;
            }
            Self::ObsidianHelm => {
                let m = 1.0_f32;
                stats.might += 0.12 * m;
                stats.armor += 1.2 * m;
            }
            Self::FrostAmulet => {
                let m = 1.0_f32;
                stats.area += 0.14 * m;
                stats.armor += 1.2 * m;
            }
            Self::ThunderBelt => {
                let m = 1.0_f32;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.might += 0.10 * m;
            }
            Self::AetherSash => {
                let m = 1.0_f32;
                stats.area += 0.12 * m;
                stats.luck += 0.12 * m;
            }
            Self::SolarRing => {
                let m = 1.0_f32;
                stats.greed += 0.20 * m;
                stats.might += 0.08 * m;
            }
            Self::AstralCrown => {
                let m = 1.0_f32;
                stats.max_hp += 22.0 * m;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
            }
            Self::SolarisBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SolarisAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SolarisHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SolarisGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SolarisGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SolarisCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SolarisMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SolarisSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SolarisBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SolarisBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SolarisPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SolarisBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SolarisVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SolarisCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SolarisPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VoidbornBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VoidbornAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VoidbornHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidbornGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VoidbornGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VoidbornCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VoidbornMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VoidbornSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidbornBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VoidbornBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VoidbornPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VoidbornBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VoidbornVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidbornCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VoidbornPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ChronoBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ChronoAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ChronoHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ChronoGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ChronoGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ChronoCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ChronoMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ChronoSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ChronoBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ChronoBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ChronoPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ChronoBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ChronoVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ChronoCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ChronoPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::StormBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StormAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::StormHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::StormGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::StormGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::StormCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StormMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::StormSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::StormBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::StormBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::StormPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StormBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::StormVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::StormCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::StormPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::FrostBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::FrostAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::FrostHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::FrostGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::FrostGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::FrostCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::FrostMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::FrostSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::FrostBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::FrostBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::FrostPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::FrostBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::FrostVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::FrostCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::FrostPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::EmberBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::EmberAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::EmberHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::EmberGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::EmberGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::EmberCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::EmberMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::EmberSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::EmberBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::EmberBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::EmberPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::EmberBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::EmberVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::EmberCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::EmberPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VerdantBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VerdantAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VerdantHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VerdantGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VerdantGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VerdantCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VerdantMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VerdantSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VerdantBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VerdantBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VerdantPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VerdantBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VerdantVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VerdantCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VerdantPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ObsidianBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ObsidianAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ObsidianHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ObsidianGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ObsidianGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ObsidianCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ObsidianMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ObsidianSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ObsidianBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ObsidianBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ObsidianPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ObsidianBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ObsidianVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ObsidianCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ObsidianPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AstralBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AstralAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AstralHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AstralGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AstralGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AstralCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AstralMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AstralSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AstralBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AstralBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AstralPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AstralBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AstralVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AstralCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AstralPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AetherBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AetherAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AetherHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AetherGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AetherGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AetherCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AetherMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AetherSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AetherBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AetherBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AetherPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AetherBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AetherVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AetherCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AetherPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AbyssalBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AbyssalAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AbyssalHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AbyssalGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AbyssalGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AbyssalCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AbyssalMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AbyssalSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AbyssalBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AbyssalBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AbyssalPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AbyssalBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AbyssalVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AbyssalCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AbyssalPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RadiantBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RadiantAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RadiantHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RadiantGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RadiantGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RadiantCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RadiantMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RadiantSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RadiantBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RadiantBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RadiantPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RadiantBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RadiantVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RadiantCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RadiantPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RunicBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RunicAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RunicHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RunicGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RunicGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RunicCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RunicMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RunicSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RunicBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RunicBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RunicPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RunicBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RunicVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RunicCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RunicPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::PrimalBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::PrimalAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::PrimalHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::PrimalGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::PrimalGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::PrimalCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::PrimalMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::PrimalSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::PrimalBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::PrimalBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::PrimalPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::PrimalBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::PrimalVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::PrimalCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::PrimalPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ApexBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ApexAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ApexHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ApexGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ApexGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ApexCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ApexMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ApexSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ApexBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ApexBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ApexPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ApexBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ApexVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ApexCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ApexPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::CrimsonBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::CrimsonAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::CrimsonHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::CrimsonGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::CrimsonCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::CrimsonMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::CrimsonSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::CrimsonBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::CrimsonPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::CrimsonBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::CrimsonVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::CrimsonPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::LunarBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::LunarAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::LunarHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::LunarGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::LunarGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::LunarCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::LunarMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::LunarSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::LunarBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::LunarBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::LunarPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::LunarBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::LunarVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::LunarCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::LunarPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SpectralBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SpectralAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SpectralHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SpectralGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SpectralGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SpectralCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SpectralMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SpectralSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SpectralBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SpectralBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SpectralPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SpectralBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SpectralVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SpectralCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SpectralPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::TitanBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::TitanAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::TitanHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::TitanGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::TitanGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::TitanCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::TitanMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::TitanSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::TitanBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::TitanBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::TitanPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::TitanBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::TitanVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::TitanCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::TitanPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::NexusBladeG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::NexusAegisG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::NexusHelmG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::NexusGreavesG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::NexusGauntletG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::NexusCloakG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::NexusMantleG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::NexusSignetG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::NexusBeltG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::NexusBracerG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::NexusPlateG2 => {
                let m = 1.0_f32;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::NexusBootsG2 => {
                let m = 1.0_f32;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::NexusVambraceG2 => {
                let m = 1.0_f32;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::NexusCircletG2 => {
                let m = 1.0_f32;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::NexusPendantG2 => {
                let m = 1.0_f32;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
        }
    }
    pub fn apply_quality(self, rarity: ItemRarity, stats: &mut Stats) {
        let extra = rarity.multiplier() - 1.0;
        match self {
            Self::WarDrum => stats.might += 0.08 * extra,
            Self::AegisCoil => {
                stats.armor += extra;
                stats.max_hp += 10.0 * extra;
            }
            Self::PhaseBoots => stats.move_speed += 22.0 * extra,
            Self::PrismLens => {
                stats.area += 0.10 * extra;
                stats.crit_chance += 0.04 * extra;
            }
            Self::ChronoSpindle => stats.cooldown = (stats.cooldown - 0.06 * extra).max(0.40),
            Self::GreedEngine => {
                stats.greed += 0.14 * extra;
                stats.luck += 0.06 * extra;
            }
            Self::CrystalCore => {
                stats.area += 0.10 * extra;
                stats.crit_chance += 0.05 * extra;
            }
            Self::StormHarness => {
                stats.cooldown = (stats.cooldown - 0.07 * extra).max(0.40);
                stats.move_speed += 12.0 * extra;
            }
            Self::TemporalOrb => {
                stats.cooldown = (stats.cooldown - 0.05 * extra).max(0.40);
                stats.area += 0.08 * extra;
            }
            Self::BastionPlate => {
                stats.armor += 1.2 * extra;
                stats.max_hp += 14.0 * extra;
            }
            Self::VoidRing => {
                stats.area += 0.12 * extra;
                stats.might += 0.06 * extra;
            }
            Self::ThunderGauntlet => {
                stats.crit_chance = (stats.crit_chance + 0.08 * extra).min(0.75);
                stats.cooldown = (stats.cooldown - 0.04 * extra).max(0.40);
            }
            Self::FrostMantle => {
                stats.armor += 1.0 * extra;
                stats.regen += 0.4 * extra;
            }
            Self::ObsidianGreaves => {
                stats.move_speed += 18.0 * extra;
                stats.might += 0.08 * extra;
            }
            Self::AetherCrown => {
                let m = extra;
                stats.area += 0.10 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonCloak => {
                let m = extra;
                stats.might += 0.10 * m;
                stats.regen += 0.4 * m;
            }
            Self::RunicShield => {
                let m = extra;
                stats.armor += 1.5 * m;
                stats.max_hp += 12.0 * m;
            }
            Self::GaleGreaves => {
                let m = extra;
                stats.move_speed += 20.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StarlightPendant => {
                let m = extra;
                stats.luck += 0.12 * m;
                stats.magnet += 0.15 * m;
            }
            Self::VenomBracers => {
                let m = extra;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
                stats.might += 0.06 * m;
            }
            Self::AstralAstrolabe => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
                stats.luck += 0.10 * m;
            }
            Self::IronPauldrons => {
                let m = extra;
                stats.armor += 1.8 * m;
                stats.max_hp += 16.0 * m;
            }
            Self::SunfireBelt => {
                let m = extra;
                stats.might += 0.12 * m;
                stats.area += 0.08 * m;
            }
            Self::ShadowHood => {
                let m = extra;
                stats.move_speed += 16.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.06 * m).min(0.75);
            }
            Self::ArcaneCodex => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.area += 0.10 * m;
            }
            Self::TitanGauntlets => {
                let m = extra;
                stats.might += 0.10 * m;
                stats.armor += 1.0 * m;
            }
            Self::DawnBlade => {
                let m = extra;
                stats.might += 0.10 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::DuskAegis => {
                let m = extra;
                stats.armor += 1.5 * m;
                stats.max_hp += 12.0 * m;
            }
            Self::MagmaGauntlets => {
                let m = extra;
                stats.might += 0.12 * m;
                stats.area += 0.08 * m;
            }
            Self::GlacierHelm => {
                let m = extra;
                stats.armor += 1.8 * m;
                stats.regen += 0.4 * m;
            }
            Self::TempestBoots => {
                let m = extra;
                stats.move_speed += 22.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidAmulet => {
                let m = extra;
                stats.area += 0.14 * m;
                stats.luck += 0.08 * m;
            }
            Self::GoldenCrown => {
                let m = extra;
                stats.greed += 0.18 * m;
                stats.luck += 0.10 * m;
            }
            Self::BloodRing => {
                let m = extra;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
                stats.might += 0.08 * m;
            }
            Self::EmeraldCloak => {
                let m = extra;
                stats.regen += 0.7 * m;
                stats.magnet += 0.20 * m;
            }
            Self::SapphireOrb => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
                stats.area += 0.10 * m;
            }
            Self::IronVambraces => {
                let m = extra;
                stats.armor += 1.6 * m;
                stats.max_hp += 16.0 * m;
            }
            Self::ZephyrCloak => {
                let m = extra;
                stats.move_speed += 24.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.06 * m).min(0.75);
            }
            Self::ChronoRing => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.07 * m).max(0.40);
                stats.luck += 0.08 * m;
            }
            Self::SolarPauldrons => {
                let m = extra;
                stats.might += 0.12 * m;
                stats.greed += 0.12 * m;
            }
            Self::AbyssalHelm => {
                let m = extra;
                stats.area += 0.14 * m;
                stats.crit_chance = (stats.crit_chance + 0.07 * m).min(0.75);
            }
            Self::RunicBelt => {
                let m = extra;
                stats.armor += 1.5 * m;
                stats.regen += 0.5 * m;
            }
            Self::SparkGreaves => {
                let m = extra;
                stats.move_speed += 18.0 * m;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
            }
            Self::VenomMask => {
                let m = extra;
                stats.might += 0.10 * m;
                stats.crit_chance = (stats.crit_chance + 0.07 * m).min(0.75);
            }
            Self::MagnetGloves => {
                let m = extra;
                stats.magnet += 0.30 * m;
                stats.greed += 0.10 * m;
            }
            Self::StarlightMantle => {
                let m = extra;
                stats.luck += 0.12 * m;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
            }
            Self::TitanChestplate => {
                let m = extra;
                stats.armor += 2.0 * m;
                stats.max_hp += 24.0 * m;
            }
            Self::PhoenixPendant => {
                let m = extra;
                stats.regen += 0.8 * m;
                stats.might += 0.08 * m;
            }
            Self::ShadowBoots => {
                let m = extra;
                stats.move_speed += 20.0 * m;
                stats.crit_chance = (stats.crit_chance + 0.08 * m).min(0.75);
            }
            Self::ArcaneOrb => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.regen += 0.5 * m;
            }
            Self::ObsidianHelm => {
                let m = extra;
                stats.might += 0.12 * m;
                stats.armor += 1.2 * m;
            }
            Self::FrostAmulet => {
                let m = extra;
                stats.area += 0.14 * m;
                stats.armor += 1.2 * m;
            }
            Self::ThunderBelt => {
                let m = extra;
                stats.cooldown = (stats.cooldown - 0.06 * m).max(0.40);
                stats.might += 0.10 * m;
            }
            Self::AetherSash => {
                let m = extra;
                stats.area += 0.12 * m;
                stats.luck += 0.12 * m;
            }
            Self::SolarRing => {
                let m = extra;
                stats.greed += 0.20 * m;
                stats.might += 0.08 * m;
            }
            Self::AstralCrown => {
                let m = extra;
                stats.max_hp += 22.0 * m;
                stats.cooldown = (stats.cooldown - 0.05 * m).max(0.40);
            }
            Self::SolarisBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SolarisAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SolarisHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SolarisGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SolarisGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SolarisCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SolarisMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SolarisSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SolarisBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SolarisBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SolarisPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SolarisBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SolarisVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SolarisCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SolarisPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VoidbornBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VoidbornAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VoidbornHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidbornGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VoidbornGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VoidbornCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VoidbornMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VoidbornSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidbornBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VoidbornBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VoidbornPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VoidbornBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VoidbornVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VoidbornCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VoidbornPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ChronoBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ChronoAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ChronoHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ChronoGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ChronoGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ChronoCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ChronoMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ChronoSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ChronoBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ChronoBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ChronoPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ChronoBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ChronoVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ChronoCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ChronoPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::StormBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StormAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::StormHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::StormGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::StormGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::StormCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StormMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::StormSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::StormBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::StormBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::StormPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::StormBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::StormVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::StormCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::StormPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::FrostBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::FrostAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::FrostHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::FrostGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::FrostGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::FrostCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::FrostMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::FrostSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::FrostBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::FrostBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::FrostPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::FrostBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::FrostVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::FrostCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::FrostPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::EmberBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::EmberAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::EmberHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::EmberGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::EmberGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::EmberCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::EmberMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::EmberSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::EmberBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::EmberBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::EmberPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::EmberBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::EmberVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::EmberCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::EmberPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VerdantBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VerdantAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VerdantHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VerdantGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VerdantGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VerdantCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VerdantMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VerdantSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VerdantBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VerdantBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::VerdantPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::VerdantBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::VerdantVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::VerdantCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::VerdantPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ObsidianBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ObsidianAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ObsidianHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ObsidianGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ObsidianGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ObsidianCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ObsidianMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ObsidianSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ObsidianBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ObsidianBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ObsidianPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ObsidianBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ObsidianVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ObsidianCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ObsidianPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AstralBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AstralAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AstralHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AstralGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AstralGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AstralCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AstralMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AstralSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AstralBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AstralBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AstralPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AstralBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AstralVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AstralCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AstralPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AetherBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AetherAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AetherHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AetherGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AetherGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AetherCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AetherMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AetherSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AetherBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AetherBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AetherPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AetherBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AetherVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AetherCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AetherPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AbyssalBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AbyssalAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AbyssalHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AbyssalGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AbyssalGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AbyssalCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AbyssalMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AbyssalSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AbyssalBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AbyssalBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::AbyssalPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::AbyssalBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::AbyssalVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::AbyssalCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::AbyssalPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RadiantBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RadiantAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RadiantHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RadiantGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RadiantGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RadiantCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RadiantMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RadiantSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RadiantBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RadiantBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RadiantPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RadiantBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RadiantVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RadiantCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RadiantPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RunicBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RunicAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RunicHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RunicGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RunicGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RunicCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RunicMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RunicSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RunicBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RunicBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::RunicPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::RunicBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::RunicVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::RunicCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::RunicPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::PrimalBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::PrimalAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::PrimalHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::PrimalGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::PrimalGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::PrimalCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::PrimalMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::PrimalSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::PrimalBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::PrimalBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::PrimalPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::PrimalBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::PrimalVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::PrimalCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::PrimalPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ApexBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ApexAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ApexHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ApexGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ApexGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ApexCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ApexMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ApexSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ApexBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ApexBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::ApexPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::ApexBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::ApexVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::ApexCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::ApexPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::CrimsonBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::CrimsonAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::CrimsonHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::CrimsonGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::CrimsonCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::CrimsonMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::CrimsonSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::CrimsonBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::CrimsonPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::CrimsonBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::CrimsonVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::CrimsonCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::CrimsonPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::LunarBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::LunarAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::LunarHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::LunarGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::LunarGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::LunarCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::LunarMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::LunarSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::LunarBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::LunarBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::LunarPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::LunarBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::LunarVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::LunarCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::LunarPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SpectralBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SpectralAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SpectralHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SpectralGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SpectralGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SpectralCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SpectralMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SpectralSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SpectralBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SpectralBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::SpectralPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::SpectralBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::SpectralVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::SpectralCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::SpectralPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::TitanBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::TitanAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::TitanHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::TitanGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::TitanGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::TitanCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::TitanMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::TitanSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::TitanBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::TitanBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::TitanPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::TitanBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::TitanVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::TitanCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::TitanPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::NexusBladeG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::NexusAegisG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::NexusHelmG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::NexusGreavesG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::NexusGauntletG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::NexusCloakG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::NexusMantleG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::NexusSignetG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::NexusBeltG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::NexusBracerG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
            Self::NexusPlateG2 => {
                let m = extra;
                stats.might += 0.09 * m;
                stats.crit_chance = (stats.crit_chance + 0.05 * m).min(0.75);
            }
            Self::NexusBootsG2 => {
                let m = extra;
                stats.max_hp += 16.0 * m;
                stats.armor += 1.1 * m;
            }
            Self::NexusVambraceG2 => {
                let m = extra;
                stats.move_speed += 15.0 * m;
                stats.cooldown = (stats.cooldown - 0.04 * m).max(0.40);
            }
            Self::NexusCircletG2 => {
                let m = extra;
                stats.area += 0.11 * m;
                stats.luck += 0.10 * m;
            }
            Self::NexusPendantG2 => {
                let m = extra;
                stats.greed += 0.16 * m;
                stats.regen += 0.7 * m;
            }
        }
    }
}

pub fn apply_gear_set(gear: &[GearKind], stats: &mut Stats) -> Option<&'static str> {
    if gear.len() < 2 {
        return None;
    }
    let has = |kind| gear.contains(&kind);
    if has(GearKind::WarDrum) && has(GearKind::PrismLens) {
        stats.might += 0.08;
        stats.crit_chance += 0.06;
        Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ")
    } else if has(GearKind::AegisCoil) && has(GearKind::PhaseBoots) {
        stats.armor += 1.0;
        stats.move_speed += 16.0;
        stats.max_hp += 12.0;
        Some("НЕПРОБИВАЕМЫЙ КОМПЛЕКТ")
    } else if has(GearKind::ChronoSpindle) && has(GearKind::GreedEngine) {
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        stats.greed += 0.12;
        Some("ХРОНО-ЭКОНОМИЧЕСКИЙ КОМПЛЕКТ")
    } else if has(GearKind::CrystalCore) && has(GearKind::StormHarness) {
        stats.might += 0.10;
        stats.area += 0.08;
        stats.cooldown = (stats.cooldown - 0.04).max(0.40);
        Some("БУРЕКРИСТАЛЬНЫЙ КОМПЛЕКТ")
    } else if has(GearKind::TemporalOrb) && has(GearKind::BastionPlate) {
        stats.might += 0.10;
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ХРОНОБАСТИОНА")
    } else if has(GearKind::VoidRing) && has(GearKind::ThunderGauntlet) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        stats.area += 0.10;
        Some("КОМПЛЕКТ ГРОЗОВОЙ ПУСТОТЫ")
    } else if has(GearKind::FrostMantle) && has(GearKind::ObsidianGreaves) {
        stats.armor += 1.5;
        stats.max_hp += 18.0;
        stats.move_speed += 14.0;
        Some("КОМПЛЕКТ ОБСИДИАНОВОГО ЛЬДА")
    } else if has(GearKind::AetherCrown) && has(GearKind::CrimsonCloak) {
        stats.might += 0.10;
        stats.area += 0.10;
        Some("КОМПЛЕКТ БАГРОВОГО ЭФИРА")
    } else if has(GearKind::RunicShield) && has(GearKind::GaleGreaves) {
        stats.armor += 1.5;
        stats.move_speed += 16.0;
        Some("КОМПЛЕКТ РУНИЧЕСКОГО ВИХРЯ")
    } else if has(GearKind::StarlightPendant) && has(GearKind::VenomBracers) {
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        stats.luck += 0.12;
        Some("КОМПЛЕКТ ЗВЁЗДНОГО ЯДА")
    } else if has(GearKind::AstralAstrolabe) && has(GearKind::IronPauldrons) {
        stats.armor += 1.5;
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        Some("КОМПЛЕКТ ЖЕЛЕЗНОЙ ЗВЕЗДЫ")
    } else if has(GearKind::SunfireBelt) && has(GearKind::ShadowHood) {
        stats.might += 0.12;
        stats.move_speed += 14.0;
        Some("КОМПЛЕКТ ТЕНИ И ПЛАМЕНИ")
    } else if has(GearKind::ArcaneCodex) && has(GearKind::TitanGauntlets) {
        stats.might += 0.10;
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        Some("КОМПЛЕКТ ТИТАНОВОЙ АРКАНЫ")
    } else if has(GearKind::DawnBlade) && has(GearKind::DuskAegis) {
        stats.might += 0.10;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ СУМЕРЕЧНОГО РАССВЕТА")
    } else if has(GearKind::MagmaGauntlets) && has(GearKind::GlacierHelm) {
        stats.might += 0.12;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛЬДА И МАГМЫ")
    } else if has(GearKind::TempestBoots) && has(GearKind::VoidAmulet) {
        stats.move_speed += 18.0;
        stats.area += 0.12;
        Some("КОМПЛЕКТ БУРИ И ПУСТОТЫ")
    } else if has(GearKind::GoldenCrown) && has(GearKind::BloodRing) {
        stats.greed += 0.20;
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        Some("КОМПЛЕКТ КРОВАВОГО ЗОЛОТА")
    } else if has(GearKind::EmeraldCloak) && has(GearKind::SapphireOrb) {
        stats.regen += 0.6;
        stats.cooldown = (stats.cooldown - 0.05).max(0.40);
        Some("КОМПЛЕКТ САПФИРОВОГО ЛИСТА")
    } else if has(GearKind::IronVambraces) && has(GearKind::ZephyrCloak) {
        stats.armor += 1.5;
        stats.move_speed += 18.0;
        Some("КОМПЛЕКТ СТАЛЬНОГО ВЕТРА")
    } else if has(GearKind::ChronoRing) && has(GearKind::SolarPauldrons) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.might += 0.10;
        Some("КОМПЛЕКТ СОЛНЕЧНОГО ВРЕМЕНИ")
    } else if has(GearKind::AbyssalHelm) && has(GearKind::RunicBelt) {
        stats.area += 0.14;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ РУН БЕЗДНЫ")
    } else if has(GearKind::SparkGreaves) && has(GearKind::VenomMask) {
        stats.move_speed += 16.0;
        stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
        Some("КОМПЛЕКТ ИСКРОВОГО ЯДА")
    } else if has(GearKind::MagnetGloves) && has(GearKind::StarlightMantle) {
        stats.magnet += 0.25;
        stats.luck += 0.12;
        Some("КОМПЛЕКТ ЗВЁЗДНОГО ПРИТЯЖЕНИЯ")
    } else if has(GearKind::TitanChestplate) && has(GearKind::PhoenixPendant) {
        stats.max_hp += 25.0;
        stats.regen += 0.7;
        Some("КОМПЛЕКТ БЕССМЕРТНОГО ТИТАНА")
    } else if has(GearKind::ShadowBoots) && has(GearKind::ArcaneOrb) {
        stats.move_speed += 16.0;
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        Some("КОМПЛЕКТ ТЕНЕВОЙ АРКАНЫ")
    } else if has(GearKind::ObsidianHelm) && has(GearKind::FrostAmulet) {
        stats.might += 0.12;
        stats.area += 0.12;
        Some("КОМПЛЕКТ ЛЕДЯНОГО ОБСИДИАНА")
    } else if has(GearKind::ThunderBelt) && has(GearKind::AetherSash) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ГРОЗОВОГО ЭФИРА")
    } else if has(GearKind::SolarRing) && has(GearKind::AstralCrown) {
        stats.greed += 0.18;
        stats.max_hp += 20.0;
        Some("КОМПЛЕКТ АСТРАЛЬНОГО СОЛНЦА")
    } else if has(GearKind::SolarisBladeG2) && has(GearKind::SolarisAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ СОЛЯРИС #1")
    } else if has(GearKind::SolarisHelmG2) && has(GearKind::SolarisGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПУСТОТНЫЙ #2")
    } else if has(GearKind::SolarisGauntletG2) && has(GearKind::SolarisCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ХРОНО #3")
    } else if has(GearKind::SolarisMantleG2) && has(GearKind::SolarisSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ГРОЗОВОЙ #4")
    } else if has(GearKind::SolarisBeltG2) && has(GearKind::SolarisBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛЕДЯНОЙ #5")
    } else if has(GearKind::SolarisPlateG2) && has(GearKind::SolarisBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПЫЛАЮЩИЙ #6")
    } else if has(GearKind::SolarisVambraceG2) && has(GearKind::SolarisCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ИЗУМРУДНЫЙ #7")
    } else if has(GearKind::SolarisPendantG2) && has(GearKind::VoidbornBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ОБСИДИАНОВЫЙ #8")
    } else if has(GearKind::VoidbornAegisG2) && has(GearKind::VoidbornHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ АСТРАЛЬНЫЙ #9")
    } else if has(GearKind::VoidbornGreavesG2) && has(GearKind::VoidbornGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЭФИРНЫЙ #10")
    } else if has(GearKind::VoidbornCloakG2) && has(GearKind::VoidbornMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ БЕЗДНЫ #11")
    } else if has(GearKind::VoidbornSignetG2) && has(GearKind::VoidbornBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЛУЧИСТЫЙ #12")
    } else if has(GearKind::VoidbornBracerG2) && has(GearKind::VoidbornPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ РУНИЧЕСКИЙ #13")
    } else if has(GearKind::VoidbornBootsG2) && has(GearKind::VoidbornVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПЕРВОРОДНЫЙ #14")
    } else if has(GearKind::VoidbornCircletG2) && has(GearKind::VoidbornPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ВЕРШИННЫЙ #15")
    } else if has(GearKind::ChronoBladeG2) && has(GearKind::ChronoAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ БАГРОВЫЙ #16")
    } else if has(GearKind::ChronoHelmG2) && has(GearKind::ChronoGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛУННЫЙ #17")
    } else if has(GearKind::ChronoGauntletG2) && has(GearKind::ChronoCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПРИЗРАЧНЫЙ #18")
    } else if has(GearKind::ChronoMantleG2) && has(GearKind::ChronoSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ТИТАНИЧЕСКИЙ #19")
    } else if has(GearKind::ChronoBeltG2) && has(GearKind::ChronoBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ НЕКСУСНЫЙ #20")
    } else if has(GearKind::ChronoPlateG2) && has(GearKind::ChronoBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ СОЛЯРИС #21")
    } else if has(GearKind::ChronoVambraceG2) && has(GearKind::ChronoCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ПУСТОТНЫЙ #22")
    } else if has(GearKind::ChronoPendantG2) && has(GearKind::StormBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ХРОНО #23")
    } else if has(GearKind::StormAegisG2) && has(GearKind::StormHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ГРОЗОВОЙ #24")
    } else if has(GearKind::StormGreavesG2) && has(GearKind::StormGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЛЕДЯНОЙ #25")
    } else if has(GearKind::StormCloakG2) && has(GearKind::StormMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПЫЛАЮЩИЙ #26")
    } else if has(GearKind::StormSignetG2) && has(GearKind::StormBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ИЗУМРУДНЫЙ #27")
    } else if has(GearKind::StormBracerG2) && has(GearKind::StormPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ОБСИДИАНОВЫЙ #28")
    } else if has(GearKind::StormBootsG2) && has(GearKind::StormVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ АСТРАЛЬНЫЙ #29")
    } else if has(GearKind::StormCircletG2) && has(GearKind::StormPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЭФИРНЫЙ #30")
    } else if has(GearKind::FrostBladeG2) && has(GearKind::FrostAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ БЕЗДНЫ #31")
    } else if has(GearKind::FrostHelmG2) && has(GearKind::FrostGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛУЧИСТЫЙ #32")
    } else if has(GearKind::FrostGauntletG2) && has(GearKind::FrostCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ РУНИЧЕСКИЙ #33")
    } else if has(GearKind::FrostMantleG2) && has(GearKind::FrostSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ПЕРВОРОДНЫЙ #34")
    } else if has(GearKind::FrostBeltG2) && has(GearKind::FrostBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ВЕРШИННЫЙ #35")
    } else if has(GearKind::FrostPlateG2) && has(GearKind::FrostBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ БАГРОВЫЙ #36")
    } else if has(GearKind::FrostVambraceG2) && has(GearKind::FrostCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЛУННЫЙ #37")
    } else if has(GearKind::FrostPendantG2) && has(GearKind::EmberBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПРИЗРАЧНЫЙ #38")
    } else if has(GearKind::EmberAegisG2) && has(GearKind::EmberHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ТИТАНИЧЕСКИЙ #39")
    } else if has(GearKind::EmberGreavesG2) && has(GearKind::EmberGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ НЕКСУСНЫЙ #40")
    } else if has(GearKind::EmberCloakG2) && has(GearKind::EmberMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ СОЛЯРИС #41")
    } else if has(GearKind::EmberSignetG2) && has(GearKind::EmberBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПУСТОТНЫЙ #42")
    } else if has(GearKind::EmberBracerG2) && has(GearKind::EmberPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ХРОНО #43")
    } else if has(GearKind::EmberBootsG2) && has(GearKind::EmberVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ГРОЗОВОЙ #44")
    } else if has(GearKind::EmberCircletG2) && has(GearKind::EmberPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЛЕДЯНОЙ #45")
    } else if has(GearKind::VerdantBladeG2) && has(GearKind::VerdantAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ПЫЛАЮЩИЙ #46")
    } else if has(GearKind::VerdantHelmG2) && has(GearKind::VerdantGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ИЗУМРУДНЫЙ #47")
    } else if has(GearKind::VerdantGauntletG2) && has(GearKind::VerdantCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ОБСИДИАНОВЫЙ #48")
    } else if has(GearKind::VerdantMantleG2) && has(GearKind::VerdantSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ АСТРАЛЬНЫЙ #49")
    } else if has(GearKind::VerdantBeltG2) && has(GearKind::VerdantBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЭФИРНЫЙ #50")
    } else if has(GearKind::VerdantPlateG2) && has(GearKind::VerdantBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ БЕЗДНЫ #51")
    } else if has(GearKind::VerdantVambraceG2) && has(GearKind::VerdantCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЛУЧИСТЫЙ #52")
    } else if has(GearKind::VerdantPendantG2) && has(GearKind::ObsidianBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ РУНИЧЕСКИЙ #53")
    } else if has(GearKind::ObsidianAegisG2) && has(GearKind::ObsidianHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПЕРВОРОДНЫЙ #54")
    } else if has(GearKind::ObsidianGreavesG2) && has(GearKind::ObsidianGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ВЕРШИННЫЙ #55")
    } else if has(GearKind::ObsidianCloakG2) && has(GearKind::ObsidianMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ БАГРОВЫЙ #56")
    } else if has(GearKind::ObsidianSignetG2) && has(GearKind::ObsidianBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЛУННЫЙ #57")
    } else if has(GearKind::ObsidianBracerG2) && has(GearKind::ObsidianPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ПРИЗРАЧНЫЙ #58")
    } else if has(GearKind::ObsidianBootsG2) && has(GearKind::ObsidianVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ТИТАНИЧЕСКИЙ #59")
    } else if has(GearKind::ObsidianCircletG2) && has(GearKind::ObsidianPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ НЕКСУСНЫЙ #60")
    } else if has(GearKind::AstralBladeG2) && has(GearKind::AstralAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ СОЛЯРИС #61")
    } else if has(GearKind::AstralHelmG2) && has(GearKind::AstralGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПУСТОТНЫЙ #62")
    } else if has(GearKind::AstralGauntletG2) && has(GearKind::AstralCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ХРОНО #63")
    } else if has(GearKind::AstralMantleG2) && has(GearKind::AstralSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ГРОЗОВОЙ #64")
    } else if has(GearKind::AstralBeltG2) && has(GearKind::AstralBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛЕДЯНОЙ #65")
    } else if has(GearKind::AstralPlateG2) && has(GearKind::AstralBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПЫЛАЮЩИЙ #66")
    } else if has(GearKind::AstralVambraceG2) && has(GearKind::AstralCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ИЗУМРУДНЫЙ #67")
    } else if has(GearKind::AstralPendantG2) && has(GearKind::AetherBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ОБСИДИАНОВЫЙ #68")
    } else if has(GearKind::AetherAegisG2) && has(GearKind::AetherHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ АСТРАЛЬНЫЙ #69")
    } else if has(GearKind::AetherGreavesG2) && has(GearKind::AetherGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЭФИРНЫЙ #70")
    } else if has(GearKind::AetherCloakG2) && has(GearKind::AetherMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ БЕЗДНЫ #71")
    } else if has(GearKind::AetherSignetG2) && has(GearKind::AetherBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЛУЧИСТЫЙ #72")
    } else if has(GearKind::AetherBracerG2) && has(GearKind::AetherPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ РУНИЧЕСКИЙ #73")
    } else if has(GearKind::AetherBootsG2) && has(GearKind::AetherVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПЕРВОРОДНЫЙ #74")
    } else if has(GearKind::AetherCircletG2) && has(GearKind::AetherPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ВЕРШИННЫЙ #75")
    } else if has(GearKind::AbyssalBladeG2) && has(GearKind::AbyssalAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ БАГРОВЫЙ #76")
    } else if has(GearKind::AbyssalHelmG2) && has(GearKind::AbyssalGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛУННЫЙ #77")
    } else if has(GearKind::AbyssalGauntletG2) && has(GearKind::AbyssalCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПРИЗРАЧНЫЙ #78")
    } else if has(GearKind::AbyssalMantleG2) && has(GearKind::AbyssalSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ТИТАНИЧЕСКИЙ #79")
    } else if has(GearKind::AbyssalBeltG2) && has(GearKind::AbyssalBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ НЕКСУСНЫЙ #80")
    } else if has(GearKind::AbyssalPlateG2) && has(GearKind::AbyssalBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ СОЛЯРИС #81")
    } else if has(GearKind::AbyssalVambraceG2) && has(GearKind::AbyssalCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ПУСТОТНЫЙ #82")
    } else if has(GearKind::AbyssalPendantG2) && has(GearKind::RadiantBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ХРОНО #83")
    } else if has(GearKind::RadiantAegisG2) && has(GearKind::RadiantHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ГРОЗОВОЙ #84")
    } else if has(GearKind::RadiantGreavesG2) && has(GearKind::RadiantGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЛЕДЯНОЙ #85")
    } else if has(GearKind::RadiantCloakG2) && has(GearKind::RadiantMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПЫЛАЮЩИЙ #86")
    } else if has(GearKind::RadiantSignetG2) && has(GearKind::RadiantBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ИЗУМРУДНЫЙ #87")
    } else if has(GearKind::RadiantBracerG2) && has(GearKind::RadiantPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ОБСИДИАНОВЫЙ #88")
    } else if has(GearKind::RadiantBootsG2) && has(GearKind::RadiantVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ АСТРАЛЬНЫЙ #89")
    } else if has(GearKind::RadiantCircletG2) && has(GearKind::RadiantPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЭФИРНЫЙ #90")
    } else if has(GearKind::RunicBladeG2) && has(GearKind::RunicAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ БЕЗДНЫ #91")
    } else if has(GearKind::RunicHelmG2) && has(GearKind::RunicGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛУЧИСТЫЙ #92")
    } else if has(GearKind::RunicGauntletG2) && has(GearKind::RunicCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ РУНИЧЕСКИЙ #93")
    } else if has(GearKind::RunicMantleG2) && has(GearKind::RunicSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ПЕРВОРОДНЫЙ #94")
    } else if has(GearKind::RunicBeltG2) && has(GearKind::RunicBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ВЕРШИННЫЙ #95")
    } else if has(GearKind::RunicPlateG2) && has(GearKind::RunicBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ БАГРОВЫЙ #96")
    } else if has(GearKind::RunicVambraceG2) && has(GearKind::RunicCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЛУННЫЙ #97")
    } else if has(GearKind::RunicPendantG2) && has(GearKind::PrimalBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПРИЗРАЧНЫЙ #98")
    } else if has(GearKind::PrimalAegisG2) && has(GearKind::PrimalHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ТИТАНИЧЕСКИЙ #99")
    } else if has(GearKind::PrimalGreavesG2) && has(GearKind::PrimalGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ НЕКСУСНЫЙ #100")
    } else if has(GearKind::PrimalCloakG2) && has(GearKind::PrimalMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ СОЛЯРИС #101")
    } else if has(GearKind::PrimalSignetG2) && has(GearKind::PrimalBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПУСТОТНЫЙ #102")
    } else if has(GearKind::PrimalBracerG2) && has(GearKind::PrimalPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ХРОНО #103")
    } else if has(GearKind::PrimalBootsG2) && has(GearKind::PrimalVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ГРОЗОВОЙ #104")
    } else if has(GearKind::PrimalCircletG2) && has(GearKind::PrimalPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЛЕДЯНОЙ #105")
    } else if has(GearKind::ApexBladeG2) && has(GearKind::ApexAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ПЫЛАЮЩИЙ #106")
    } else if has(GearKind::ApexHelmG2) && has(GearKind::ApexGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ИЗУМРУДНЫЙ #107")
    } else if has(GearKind::ApexGauntletG2) && has(GearKind::ApexCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ОБСИДИАНОВЫЙ #108")
    } else if has(GearKind::ApexMantleG2) && has(GearKind::ApexSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ АСТРАЛЬНЫЙ #109")
    } else if has(GearKind::ApexBeltG2) && has(GearKind::ApexBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЭФИРНЫЙ #110")
    } else if has(GearKind::ApexPlateG2) && has(GearKind::ApexBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ БЕЗДНЫ #111")
    } else if has(GearKind::ApexVambraceG2) && has(GearKind::ApexCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЛУЧИСТЫЙ #112")
    } else if has(GearKind::ApexPendantG2) && has(GearKind::CrimsonBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ РУНИЧЕСКИЙ #113")
    } else if has(GearKind::CrimsonAegisG2) && has(GearKind::CrimsonHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПЕРВОРОДНЫЙ #114")
    } else if has(GearKind::CrimsonGreavesG2) && has(GearKind::CrimsonGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ВЕРШИННЫЙ #115")
    } else if has(GearKind::CrimsonCloakG2) && has(GearKind::CrimsonMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ БАГРОВЫЙ #116")
    } else if has(GearKind::CrimsonSignetG2) && has(GearKind::CrimsonBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЛУННЫЙ #117")
    } else if has(GearKind::CrimsonBracerG2) && has(GearKind::CrimsonPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ПРИЗРАЧНЫЙ #118")
    } else if has(GearKind::CrimsonBootsG2) && has(GearKind::CrimsonVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ТИТАНИЧЕСКИЙ #119")
    } else if has(GearKind::CrimsonCircletG2) && has(GearKind::CrimsonPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ НЕКСУСНЫЙ #120")
    } else if has(GearKind::LunarBladeG2) && has(GearKind::LunarAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ СОЛЯРИС #121")
    } else if has(GearKind::LunarHelmG2) && has(GearKind::LunarGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПУСТОТНЫЙ #122")
    } else if has(GearKind::LunarGauntletG2) && has(GearKind::LunarCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ХРОНО #123")
    } else if has(GearKind::LunarMantleG2) && has(GearKind::LunarSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ГРОЗОВОЙ #124")
    } else if has(GearKind::LunarBeltG2) && has(GearKind::LunarBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛЕДЯНОЙ #125")
    } else if has(GearKind::LunarPlateG2) && has(GearKind::LunarBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПЫЛАЮЩИЙ #126")
    } else if has(GearKind::LunarVambraceG2) && has(GearKind::LunarCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ИЗУМРУДНЫЙ #127")
    } else if has(GearKind::LunarPendantG2) && has(GearKind::SpectralBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ОБСИДИАНОВЫЙ #128")
    } else if has(GearKind::SpectralAegisG2) && has(GearKind::SpectralHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ АСТРАЛЬНЫЙ #129")
    } else if has(GearKind::SpectralGreavesG2) && has(GearKind::SpectralGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЭФИРНЫЙ #130")
    } else if has(GearKind::SpectralCloakG2) && has(GearKind::SpectralMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ БЕЗДНЫ #131")
    } else if has(GearKind::SpectralSignetG2) && has(GearKind::SpectralBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЛУЧИСТЫЙ #132")
    } else if has(GearKind::SpectralBracerG2) && has(GearKind::SpectralPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ РУНИЧЕСКИЙ #133")
    } else if has(GearKind::SpectralBootsG2) && has(GearKind::SpectralVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПЕРВОРОДНЫЙ #134")
    } else if has(GearKind::SpectralCircletG2) && has(GearKind::SpectralPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ВЕРШИННЫЙ #135")
    } else if has(GearKind::TitanBladeG2) && has(GearKind::TitanAegisG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ БАГРОВЫЙ #136")
    } else if has(GearKind::TitanHelmG2) && has(GearKind::TitanGreavesG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ЛУННЫЙ #137")
    } else if has(GearKind::TitanGauntletG2) && has(GearKind::TitanCloakG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ПРИЗРАЧНЫЙ #138")
    } else if has(GearKind::TitanMantleG2) && has(GearKind::TitanSignetG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ТИТАНИЧЕСКИЙ #139")
    } else if has(GearKind::TitanBeltG2) && has(GearKind::TitanBracerG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ НЕКСУСНЫЙ #140")
    } else if has(GearKind::TitanPlateG2) && has(GearKind::TitanBootsG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ СОЛЯРИС #141")
    } else if has(GearKind::TitanVambraceG2) && has(GearKind::TitanCircletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ПУСТОТНЫЙ #142")
    } else if has(GearKind::TitanPendantG2) && has(GearKind::NexusBladeG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ХРОНО #143")
    } else if has(GearKind::NexusAegisG2) && has(GearKind::NexusHelmG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ГРОЗОВОЙ #144")
    } else if has(GearKind::NexusGreavesG2) && has(GearKind::NexusGauntletG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ЛЕДЯНОЙ #145")
    } else if has(GearKind::NexusCloakG2) && has(GearKind::NexusMantleG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ ПЫЛАЮЩИЙ #146")
    } else if has(GearKind::NexusSignetG2) && has(GearKind::NexusBeltG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ИЗУМРУДНЫЙ #147")
    } else if has(GearKind::NexusBracerG2) && has(GearKind::NexusPlateG2) {
        stats.might += 0.12;
        stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
        Some("КОМПЛЕКТ ОБСИДИАНОВЫЙ #148")
    } else if has(GearKind::NexusBootsG2) && has(GearKind::NexusVambraceG2) {
        stats.max_hp += 20.0;
        stats.armor += 1.5;
        Some("КОМПЛЕКТ АСТРАЛЬНЫЙ #149")
    } else if has(GearKind::NexusCircletG2) && has(GearKind::NexusPendantG2) {
        stats.cooldown = (stats.cooldown - 0.06).max(0.40);
        stats.luck += 0.10;
        Some("КОМПЛЕКТ ЭФИРНЫЙ #150")
    } else {
        None
    }
}

pub fn apply_gear_affinities(
    gear: &[GearKind],
    weapons: &[WeaponKind],
    passives: &[PassiveKind],
    stats: &mut Stats,
) {
    for item in gear {
        match item {
            GearKind::WarDrum
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Shotgun | WeaponKind::Boomerang)) =>
            {
                stats.might += 0.05
            }
            GearKind::AegisCoil
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Orbit | WeaponKind::Aura)) =>
            {
                stats.armor += 1.0
            }
            GearKind::PhaseBoots
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Knife | WeaponKind::Boomerang)) =>
            {
                stats.cooldown = (stats.cooldown - 0.04).max(0.42)
            }
            GearKind::PrismLens
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Lightning | WeaponKind::Pistol)) =>
            {
                stats.crit_chance += 0.05
            }
            GearKind::ChronoSpindle
                if weapons.contains(&WeaponKind::Lightning)
                    && passives.contains(&PassiveKind::Luck) =>
            {
                stats.luck += 0.10
            }
            GearKind::GreedEngine if passives.contains(&PassiveKind::Magnet) => stats.greed += 0.10,
            GearKind::CrystalCore
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Orbit | WeaponKind::Aura)) =>
            {
                stats.area += 0.08
            }
            GearKind::StormHarness
                if weapons
                    .iter()
                    .any(|kind| matches!(kind, WeaponKind::Lightning | WeaponKind::Pistol)) =>
            {
                stats.move_speed += 10.0
            }
            GearKind::TemporalOrb
                if weapons.contains(&WeaponKind::Boomerang)
                    && passives.contains(&PassiveKind::Cooldown) =>
            {
                stats.cooldown = (stats.cooldown - 0.05).max(0.40)
            }
            GearKind::BastionPlate
                if weapons.contains(&WeaponKind::Aura)
                    && passives.contains(&PassiveKind::Armor) =>
            {
                stats.armor += 1.0
            }
            GearKind::VoidRing if weapons.contains(&WeaponKind::Mine) => stats.area += 0.08,
            GearKind::ThunderGauntlet if weapons.contains(&WeaponKind::Lightning) => {
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75)
            }
            GearKind::FrostMantle if weapons.contains(&WeaponKind::Orbit) => stats.armor += 0.8,
            GearKind::ObsidianGreaves if weapons.contains(&WeaponKind::Shotgun) => {
                stats.might += 0.06
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gear_catalog_is_unique_and_slot_limited() {
        for (index, item) in GearKind::ALL.iter().enumerate() {
            assert!(!GearKind::ALL[index + 1..].contains(item));
        }
        assert_eq!(GearKind::ALL.len(), 356);
        assert_eq!(GearKind::MAX_SLOTS, 2);
    }
    #[test]
    fn gear_affinity_requires_the_matching_build_piece() {
        let mut plain = Stats::default();
        apply_gear_affinities(&[GearKind::WarDrum], &[WeaponKind::Pistol], &[], &mut plain);
        assert_eq!(plain.might, 1.0);
        let mut matched = Stats::default();
        apply_gear_affinities(
            &[GearKind::WarDrum],
            &[WeaponKind::Shotgun],
            &[],
            &mut matched,
        );
        assert!(matched.might > 1.0);
    }
    #[test]
    fn rarity_rolls_and_quality_scale_item_effects() {
        assert_eq!(ItemRarity::roll(1.0, 0.0), ItemRarity::Legendary);
        assert_eq!(ItemRarity::roll(1.0, 0.99), ItemRarity::Common);
        let mut common = Stats::default();
        GearKind::WarDrum.apply(&mut common);
        GearKind::WarDrum.apply_quality(ItemRarity::Common, &mut common);
        let mut legendary = Stats::default();
        GearKind::WarDrum.apply(&mut legendary);
        GearKind::WarDrum.apply_quality(ItemRarity::Legendary, &mut legendary);
        assert!(legendary.might > common.might);
    }

    #[test]
    fn matching_two_piece_gear_set_grants_a_distinct_bonus() {
        let mut stats = Stats::default();
        assert!(apply_gear_set(&[GearKind::WarDrum], &mut stats).is_none());
        let name = apply_gear_set(&[GearKind::WarDrum, GearKind::PrismLens], &mut stats);
        assert_eq!(name, Some("АРСЕНАЛЬНЫЙ КОМПЛЕКТ"));
        assert!(stats.crit_chance > Stats::default().crit_chance);
    }
}
