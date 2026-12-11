//! Run-only relics: rare one-time picks with meaningful trade-offs.
use crate::game::Stats;
use crate::math::Rgba;

/// A relic can be selected once per run. Three slots keep choices meaningful.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelicKind {
    EmberCore,
    BastionSigil,
    ChronoGear,
    BloodChalice,
    HuntersLens,
    WindFeather,
    FortuneDie,
    CollectorsBell,
    TitanHeart,
    VoidPrism,
    GoldScarab,
    EchoCrown,
    LeviathanScale,
    PhoenixAsh,
    RiftCompass,
    BloodMoonIdol,
    PrismaticShard,
    StormCapacitor,
    ChronoPendulum,
    SolarAegis,
    VoidHeart,
    ThunderEmblem,
    FrostCrystal,
    ObsidianShard,
    AetherLens,
    CrimsonFang,
    RunicPlate,
    GaleBoots,
    StarlightOrb,
    VenomVial,
    AstralCompass,
    IronHeart,
    SunfireCore,
    ShadowCloak,
    ArcaneTome,
    TitanCrest,
    DawnPrism,
    DuskSigil,
    MagmaHeart,
    GlacierShard,
    TempestBell,
    VoidKey,
    GoldenIdol,
    BloodRuby,
    EmeraldLeaf,
    SapphireEye,
    IronBuckler,
    ZephyrPlume,
    ChronoHourglass,
    SolarCrown,
    AbyssalPearl,
    RunicStone,
    SparkCoil,
    VenomFang,
    MagnetCore,
    StarlightShard,
    TitanSigil,
    PhoenixFeather,
    ShadowOrb,
    ArcaneChalice,
    ObsidianRing,
    FrostSigil,
    ThunderCore,
    AetherCrown,
    SolarScarab,
    AstralHeart,
    SolarisSigilV2,
    SolarisCoreV2,
    SolarisShardV2,
    SolarisTotemV2,
    SolarisReliquaryV2,
    SolarisOrbV2,
    SolarisTalismanV2,
    SolarisBeaconV2,
    SolarisChaliceV2,
    SolarisMirrorV2,
    SolarisCompassV2,
    SolarisLanternV2,
    SolarisSealV2,
    SolarisIdolV2,
    SolarisMedallionV2,
    VoidbornSigilV2,
    VoidbornCoreV2,
    VoidbornShardV2,
    VoidbornTotemV2,
    VoidbornReliquaryV2,
    VoidbornOrbV2,
    VoidbornTalismanV2,
    VoidbornBeaconV2,
    VoidbornChaliceV2,
    VoidbornMirrorV2,
    VoidbornCompassV2,
    VoidbornLanternV2,
    VoidbornSealV2,
    VoidbornIdolV2,
    VoidbornMedallionV2,
    ChronoSigilV2,
    ChronoCoreV2,
    ChronoShardV2,
    ChronoTotemV2,
    ChronoReliquaryV2,
    ChronoOrbV2,
    ChronoTalismanV2,
    ChronoBeaconV2,
    ChronoChaliceV2,
    ChronoMirrorV2,
    ChronoCompassV2,
    ChronoLanternV2,
    ChronoSealV2,
    ChronoIdolV2,
    ChronoMedallionV2,
    StormSigilV2,
    StormCoreV2,
    StormShardV2,
    StormTotemV2,
    StormReliquaryV2,
    StormOrbV2,
    StormTalismanV2,
    StormBeaconV2,
    StormChaliceV2,
    StormMirrorV2,
    StormCompassV2,
    StormLanternV2,
    StormSealV2,
    StormIdolV2,
    StormMedallionV2,
    FrostSigilV2,
    FrostCoreV2,
    FrostShardV2,
    FrostTotemV2,
    FrostReliquaryV2,
    FrostOrbV2,
    FrostTalismanV2,
    FrostBeaconV2,
    FrostChaliceV2,
    FrostMirrorV2,
    FrostCompassV2,
    FrostLanternV2,
    FrostSealV2,
    FrostIdolV2,
    FrostMedallionV2,
    EmberSigilV2,
    EmberCoreV2,
    EmberShardV2,
    EmberTotemV2,
    EmberReliquaryV2,
    EmberOrbV2,
    EmberTalismanV2,
    EmberBeaconV2,
    EmberChaliceV2,
    EmberMirrorV2,
    EmberCompassV2,
    EmberLanternV2,
    EmberSealV2,
    EmberIdolV2,
    EmberMedallionV2,
    VerdantSigilV2,
    VerdantCoreV2,
    VerdantShardV2,
    VerdantTotemV2,
    VerdantReliquaryV2,
    VerdantOrbV2,
    VerdantTalismanV2,
    VerdantBeaconV2,
    VerdantChaliceV2,
    VerdantMirrorV2,
    VerdantCompassV2,
    VerdantLanternV2,
    VerdantSealV2,
    VerdantIdolV2,
    VerdantMedallionV2,
    ObsidianSigilV2,
    ObsidianCoreV2,
    ObsidianShardV2,
    ObsidianTotemV2,
    ObsidianReliquaryV2,
    ObsidianOrbV2,
    ObsidianTalismanV2,
    ObsidianBeaconV2,
    ObsidianChaliceV2,
    ObsidianMirrorV2,
    ObsidianCompassV2,
    ObsidianLanternV2,
    ObsidianSealV2,
    ObsidianIdolV2,
    ObsidianMedallionV2,
    AstralSigilV2,
    AstralCoreV2,
    AstralShardV2,
    AstralTotemV2,
    AstralReliquaryV2,
    AstralOrbV2,
    AstralTalismanV2,
    AstralBeaconV2,
    AstralChaliceV2,
    AstralMirrorV2,
    AstralCompassV2,
    AstralLanternV2,
    AstralSealV2,
    AstralIdolV2,
    AstralMedallionV2,
    AetherSigilV2,
    AetherCoreV2,
    AetherShardV2,
    AetherTotemV2,
    AetherReliquaryV2,
    AetherOrbV2,
    AetherTalismanV2,
    AetherBeaconV2,
    AetherChaliceV2,
    AetherMirrorV2,
    AetherCompassV2,
    AetherLanternV2,
    AetherSealV2,
    AetherIdolV2,
    AetherMedallionV2,
    AbyssalSigilV2,
    AbyssalCoreV2,
    AbyssalShardV2,
    AbyssalTotemV2,
    AbyssalReliquaryV2,
    AbyssalOrbV2,
    AbyssalTalismanV2,
    AbyssalBeaconV2,
    AbyssalChaliceV2,
    AbyssalMirrorV2,
    AbyssalCompassV2,
    AbyssalLanternV2,
    AbyssalSealV2,
    AbyssalIdolV2,
    AbyssalMedallionV2,
    RadiantSigilV2,
    RadiantCoreV2,
    RadiantShardV2,
    RadiantTotemV2,
    RadiantReliquaryV2,
    RadiantOrbV2,
    RadiantTalismanV2,
    RadiantBeaconV2,
    RadiantChaliceV2,
    RadiantMirrorV2,
    RadiantCompassV2,
    RadiantLanternV2,
    RadiantSealV2,
    RadiantIdolV2,
    RadiantMedallionV2,
    RunicSigilV2,
    RunicCoreV2,
    RunicShardV2,
    RunicTotemV2,
    RunicReliquaryV2,
    RunicOrbV2,
    RunicTalismanV2,
    RunicBeaconV2,
    RunicChaliceV2,
    RunicMirrorV2,
    RunicCompassV2,
    RunicLanternV2,
    RunicSealV2,
    RunicIdolV2,
    RunicMedallionV2,
    PrimalSigilV2,
    PrimalCoreV2,
    PrimalShardV2,
    PrimalTotemV2,
    PrimalReliquaryV2,
    PrimalOrbV2,
    PrimalTalismanV2,
    PrimalBeaconV2,
    PrimalChaliceV2,
    PrimalMirrorV2,
    PrimalCompassV2,
    PrimalLanternV2,
    PrimalSealV2,
    PrimalIdolV2,
    PrimalMedallionV2,
    ApexSigilV2,
    ApexCoreV2,
    ApexShardV2,
    ApexTotemV2,
    ApexReliquaryV2,
    ApexOrbV2,
    ApexTalismanV2,
    ApexBeaconV2,
    ApexChaliceV2,
    ApexMirrorV2,
    ApexCompassV2,
    ApexLanternV2,
    ApexSealV2,
    ApexIdolV2,
    ApexMedallionV2,
    CrimsonSigilV2,
    CrimsonCoreV2,
    CrimsonShardV2,
    CrimsonTotemV2,
    CrimsonReliquaryV2,
    CrimsonOrbV2,
    CrimsonTalismanV2,
    CrimsonBeaconV2,
    CrimsonChaliceV2,
    CrimsonMirrorV2,
    CrimsonCompassV2,
    CrimsonLanternV2,
    CrimsonSealV2,
    CrimsonIdolV2,
    CrimsonMedallionV2,
    LunarSigilV2,
    LunarCoreV2,
    LunarShardV2,
    LunarTotemV2,
    LunarReliquaryV2,
    LunarOrbV2,
    LunarTalismanV2,
    LunarBeaconV2,
    LunarChaliceV2,
    LunarMirrorV2,
    LunarCompassV2,
    LunarLanternV2,
    LunarSealV2,
    LunarIdolV2,
    LunarMedallionV2,
    SpectralSigilV2,
    SpectralCoreV2,
    SpectralShardV2,
    SpectralTotemV2,
    SpectralReliquaryV2,
    SpectralOrbV2,
    SpectralTalismanV2,
    SpectralBeaconV2,
    SpectralChaliceV2,
    SpectralMirrorV2,
    SpectralCompassV2,
    SpectralLanternV2,
    SpectralSealV2,
    SpectralIdolV2,
    SpectralMedallionV2,
    TitanSigilV2,
    TitanCoreV2,
    TitanShardV2,
    TitanTotemV2,
    TitanReliquaryV2,
    TitanOrbV2,
    TitanTalismanV2,
    TitanBeaconV2,
    TitanChaliceV2,
    TitanMirrorV2,
    TitanCompassV2,
    TitanLanternV2,
    TitanSealV2,
    TitanIdolV2,
    TitanMedallionV2,
    NexusSigilV2,
    NexusCoreV2,
    NexusShardV2,
    NexusTotemV2,
    NexusReliquaryV2,
    NexusOrbV2,
    NexusTalismanV2,
    NexusBeaconV2,
    NexusChaliceV2,
    NexusMirrorV2,
    NexusCompassV2,
    NexusLanternV2,
    NexusSealV2,
    NexusIdolV2,
    NexusMedallionV2,
}
impl RelicKind {
    pub const ALL: [RelicKind; 366] = [
        Self::EmberCore,
        Self::BastionSigil,
        Self::ChronoGear,
        Self::BloodChalice,
        Self::HuntersLens,
        Self::WindFeather,
        Self::FortuneDie,
        Self::CollectorsBell,
        Self::TitanHeart,
        Self::VoidPrism,
        Self::GoldScarab,
        Self::EchoCrown,
        Self::LeviathanScale,
        Self::PhoenixAsh,
        Self::RiftCompass,
        Self::BloodMoonIdol,
        Self::PrismaticShard,
        Self::StormCapacitor,
        Self::ChronoPendulum,
        Self::SolarAegis,
        Self::VoidHeart,
        Self::ThunderEmblem,
        Self::FrostCrystal,
        Self::ObsidianShard,
        Self::AetherLens,
        Self::CrimsonFang,
        Self::RunicPlate,
        Self::GaleBoots,
        Self::StarlightOrb,
        Self::VenomVial,
        Self::AstralCompass,
        Self::IronHeart,
        Self::SunfireCore,
        Self::ShadowCloak,
        Self::ArcaneTome,
        Self::TitanCrest,
        Self::DawnPrism,
        Self::DuskSigil,
        Self::MagmaHeart,
        Self::GlacierShard,
        Self::TempestBell,
        Self::VoidKey,
        Self::GoldenIdol,
        Self::BloodRuby,
        Self::EmeraldLeaf,
        Self::SapphireEye,
        Self::IronBuckler,
        Self::ZephyrPlume,
        Self::ChronoHourglass,
        Self::SolarCrown,
        Self::AbyssalPearl,
        Self::RunicStone,
        Self::SparkCoil,
        Self::VenomFang,
        Self::MagnetCore,
        Self::StarlightShard,
        Self::TitanSigil,
        Self::PhoenixFeather,
        Self::ShadowOrb,
        Self::ArcaneChalice,
        Self::ObsidianRing,
        Self::FrostSigil,
        Self::ThunderCore,
        Self::AetherCrown,
        Self::SolarScarab,
        Self::AstralHeart,
        Self::SolarisSigilV2,
        Self::SolarisCoreV2,
        Self::SolarisShardV2,
        Self::SolarisTotemV2,
        Self::SolarisReliquaryV2,
        Self::SolarisOrbV2,
        Self::SolarisTalismanV2,
        Self::SolarisBeaconV2,
        Self::SolarisChaliceV2,
        Self::SolarisMirrorV2,
        Self::SolarisCompassV2,
        Self::SolarisLanternV2,
        Self::SolarisSealV2,
        Self::SolarisIdolV2,
        Self::SolarisMedallionV2,
        Self::VoidbornSigilV2,
        Self::VoidbornCoreV2,
        Self::VoidbornShardV2,
        Self::VoidbornTotemV2,
        Self::VoidbornReliquaryV2,
        Self::VoidbornOrbV2,
        Self::VoidbornTalismanV2,
        Self::VoidbornBeaconV2,
        Self::VoidbornChaliceV2,
        Self::VoidbornMirrorV2,
        Self::VoidbornCompassV2,
        Self::VoidbornLanternV2,
        Self::VoidbornSealV2,
        Self::VoidbornIdolV2,
        Self::VoidbornMedallionV2,
        Self::ChronoSigilV2,
        Self::ChronoCoreV2,
        Self::ChronoShardV2,
        Self::ChronoTotemV2,
        Self::ChronoReliquaryV2,
        Self::ChronoOrbV2,
        Self::ChronoTalismanV2,
        Self::ChronoBeaconV2,
        Self::ChronoChaliceV2,
        Self::ChronoMirrorV2,
        Self::ChronoCompassV2,
        Self::ChronoLanternV2,
        Self::ChronoSealV2,
        Self::ChronoIdolV2,
        Self::ChronoMedallionV2,
        Self::StormSigilV2,
        Self::StormCoreV2,
        Self::StormShardV2,
        Self::StormTotemV2,
        Self::StormReliquaryV2,
        Self::StormOrbV2,
        Self::StormTalismanV2,
        Self::StormBeaconV2,
        Self::StormChaliceV2,
        Self::StormMirrorV2,
        Self::StormCompassV2,
        Self::StormLanternV2,
        Self::StormSealV2,
        Self::StormIdolV2,
        Self::StormMedallionV2,
        Self::FrostSigilV2,
        Self::FrostCoreV2,
        Self::FrostShardV2,
        Self::FrostTotemV2,
        Self::FrostReliquaryV2,
        Self::FrostOrbV2,
        Self::FrostTalismanV2,
        Self::FrostBeaconV2,
        Self::FrostChaliceV2,
        Self::FrostMirrorV2,
        Self::FrostCompassV2,
        Self::FrostLanternV2,
        Self::FrostSealV2,
        Self::FrostIdolV2,
        Self::FrostMedallionV2,
        Self::EmberSigilV2,
        Self::EmberCoreV2,
        Self::EmberShardV2,
        Self::EmberTotemV2,
        Self::EmberReliquaryV2,
        Self::EmberOrbV2,
        Self::EmberTalismanV2,
        Self::EmberBeaconV2,
        Self::EmberChaliceV2,
        Self::EmberMirrorV2,
        Self::EmberCompassV2,
        Self::EmberLanternV2,
        Self::EmberSealV2,
        Self::EmberIdolV2,
        Self::EmberMedallionV2,
        Self::VerdantSigilV2,
        Self::VerdantCoreV2,
        Self::VerdantShardV2,
        Self::VerdantTotemV2,
        Self::VerdantReliquaryV2,
        Self::VerdantOrbV2,
        Self::VerdantTalismanV2,
        Self::VerdantBeaconV2,
        Self::VerdantChaliceV2,
        Self::VerdantMirrorV2,
        Self::VerdantCompassV2,
        Self::VerdantLanternV2,
        Self::VerdantSealV2,
        Self::VerdantIdolV2,
        Self::VerdantMedallionV2,
        Self::ObsidianSigilV2,
        Self::ObsidianCoreV2,
        Self::ObsidianShardV2,
        Self::ObsidianTotemV2,
        Self::ObsidianReliquaryV2,
        Self::ObsidianOrbV2,
        Self::ObsidianTalismanV2,
        Self::ObsidianBeaconV2,
        Self::ObsidianChaliceV2,
        Self::ObsidianMirrorV2,
        Self::ObsidianCompassV2,
        Self::ObsidianLanternV2,
        Self::ObsidianSealV2,
        Self::ObsidianIdolV2,
        Self::ObsidianMedallionV2,
        Self::AstralSigilV2,
        Self::AstralCoreV2,
        Self::AstralShardV2,
        Self::AstralTotemV2,
        Self::AstralReliquaryV2,
        Self::AstralOrbV2,
        Self::AstralTalismanV2,
        Self::AstralBeaconV2,
        Self::AstralChaliceV2,
        Self::AstralMirrorV2,
        Self::AstralCompassV2,
        Self::AstralLanternV2,
        Self::AstralSealV2,
        Self::AstralIdolV2,
        Self::AstralMedallionV2,
        Self::AetherSigilV2,
        Self::AetherCoreV2,
        Self::AetherShardV2,
        Self::AetherTotemV2,
        Self::AetherReliquaryV2,
        Self::AetherOrbV2,
        Self::AetherTalismanV2,
        Self::AetherBeaconV2,
        Self::AetherChaliceV2,
        Self::AetherMirrorV2,
        Self::AetherCompassV2,
        Self::AetherLanternV2,
        Self::AetherSealV2,
        Self::AetherIdolV2,
        Self::AetherMedallionV2,
        Self::AbyssalSigilV2,
        Self::AbyssalCoreV2,
        Self::AbyssalShardV2,
        Self::AbyssalTotemV2,
        Self::AbyssalReliquaryV2,
        Self::AbyssalOrbV2,
        Self::AbyssalTalismanV2,
        Self::AbyssalBeaconV2,
        Self::AbyssalChaliceV2,
        Self::AbyssalMirrorV2,
        Self::AbyssalCompassV2,
        Self::AbyssalLanternV2,
        Self::AbyssalSealV2,
        Self::AbyssalIdolV2,
        Self::AbyssalMedallionV2,
        Self::RadiantSigilV2,
        Self::RadiantCoreV2,
        Self::RadiantShardV2,
        Self::RadiantTotemV2,
        Self::RadiantReliquaryV2,
        Self::RadiantOrbV2,
        Self::RadiantTalismanV2,
        Self::RadiantBeaconV2,
        Self::RadiantChaliceV2,
        Self::RadiantMirrorV2,
        Self::RadiantCompassV2,
        Self::RadiantLanternV2,
        Self::RadiantSealV2,
        Self::RadiantIdolV2,
        Self::RadiantMedallionV2,
        Self::RunicSigilV2,
        Self::RunicCoreV2,
        Self::RunicShardV2,
        Self::RunicTotemV2,
        Self::RunicReliquaryV2,
        Self::RunicOrbV2,
        Self::RunicTalismanV2,
        Self::RunicBeaconV2,
        Self::RunicChaliceV2,
        Self::RunicMirrorV2,
        Self::RunicCompassV2,
        Self::RunicLanternV2,
        Self::RunicSealV2,
        Self::RunicIdolV2,
        Self::RunicMedallionV2,
        Self::PrimalSigilV2,
        Self::PrimalCoreV2,
        Self::PrimalShardV2,
        Self::PrimalTotemV2,
        Self::PrimalReliquaryV2,
        Self::PrimalOrbV2,
        Self::PrimalTalismanV2,
        Self::PrimalBeaconV2,
        Self::PrimalChaliceV2,
        Self::PrimalMirrorV2,
        Self::PrimalCompassV2,
        Self::PrimalLanternV2,
        Self::PrimalSealV2,
        Self::PrimalIdolV2,
        Self::PrimalMedallionV2,
        Self::ApexSigilV2,
        Self::ApexCoreV2,
        Self::ApexShardV2,
        Self::ApexTotemV2,
        Self::ApexReliquaryV2,
        Self::ApexOrbV2,
        Self::ApexTalismanV2,
        Self::ApexBeaconV2,
        Self::ApexChaliceV2,
        Self::ApexMirrorV2,
        Self::ApexCompassV2,
        Self::ApexLanternV2,
        Self::ApexSealV2,
        Self::ApexIdolV2,
        Self::ApexMedallionV2,
        Self::CrimsonSigilV2,
        Self::CrimsonCoreV2,
        Self::CrimsonShardV2,
        Self::CrimsonTotemV2,
        Self::CrimsonReliquaryV2,
        Self::CrimsonOrbV2,
        Self::CrimsonTalismanV2,
        Self::CrimsonBeaconV2,
        Self::CrimsonChaliceV2,
        Self::CrimsonMirrorV2,
        Self::CrimsonCompassV2,
        Self::CrimsonLanternV2,
        Self::CrimsonSealV2,
        Self::CrimsonIdolV2,
        Self::CrimsonMedallionV2,
        Self::LunarSigilV2,
        Self::LunarCoreV2,
        Self::LunarShardV2,
        Self::LunarTotemV2,
        Self::LunarReliquaryV2,
        Self::LunarOrbV2,
        Self::LunarTalismanV2,
        Self::LunarBeaconV2,
        Self::LunarChaliceV2,
        Self::LunarMirrorV2,
        Self::LunarCompassV2,
        Self::LunarLanternV2,
        Self::LunarSealV2,
        Self::LunarIdolV2,
        Self::LunarMedallionV2,
        Self::SpectralSigilV2,
        Self::SpectralCoreV2,
        Self::SpectralShardV2,
        Self::SpectralTotemV2,
        Self::SpectralReliquaryV2,
        Self::SpectralOrbV2,
        Self::SpectralTalismanV2,
        Self::SpectralBeaconV2,
        Self::SpectralChaliceV2,
        Self::SpectralMirrorV2,
        Self::SpectralCompassV2,
        Self::SpectralLanternV2,
        Self::SpectralSealV2,
        Self::SpectralIdolV2,
        Self::SpectralMedallionV2,
        Self::TitanSigilV2,
        Self::TitanCoreV2,
        Self::TitanShardV2,
        Self::TitanTotemV2,
        Self::TitanReliquaryV2,
        Self::TitanOrbV2,
        Self::TitanTalismanV2,
        Self::TitanBeaconV2,
        Self::TitanChaliceV2,
        Self::TitanMirrorV2,
        Self::TitanCompassV2,
        Self::TitanLanternV2,
        Self::TitanSealV2,
        Self::TitanIdolV2,
        Self::TitanMedallionV2,
        Self::NexusSigilV2,
        Self::NexusCoreV2,
        Self::NexusShardV2,
        Self::NexusTotemV2,
        Self::NexusReliquaryV2,
        Self::NexusOrbV2,
        Self::NexusTalismanV2,
        Self::NexusBeaconV2,
        Self::NexusChaliceV2,
        Self::NexusMirrorV2,
        Self::NexusCompassV2,
        Self::NexusLanternV2,
        Self::NexusSealV2,
        Self::NexusIdolV2,
        Self::NexusMedallionV2,
    ];
    pub const MAX_SLOTS: usize = 3;
    pub fn name(self) -> &'static str {
        match self {
            Self::EmberCore => "Угольное сердце",
            Self::BastionSigil => "Печать бастиона",
            Self::ChronoGear => "Шестерня времени",
            Self::BloodChalice => "Кровавый кубок",
            Self::HuntersLens => "Линза охотника",
            Self::WindFeather => "Перо ветра",
            Self::FortuneDie => "Кость фортуны",
            Self::CollectorsBell => "Колокол сборщика",
            Self::TitanHeart => "Сердце титана",
            Self::VoidPrism => "Призма пустоты",
            Self::GoldScarab => "Золотой скарабей",
            Self::EchoCrown => "Корона эха",
            Self::LeviathanScale => "Чешуя левиафана",
            Self::PhoenixAsh => "Пепел феникса",
            Self::RiftCompass => "Компас разлома",
            Self::BloodMoonIdol => "Идол кровавой луны",
            Self::PrismaticShard => "Призматический осколок",
            Self::StormCapacitor => "Грозовой конденсатор",
            Self::ChronoPendulum => "Маятник времени",
            Self::SolarAegis => "Солнечная эгида",
            Self::VoidHeart => "Сердце пустоты",
            Self::ThunderEmblem => "Эмблема грома",
            Self::FrostCrystal => "Ледяной кристалл",
            Self::ObsidianShard => "Обсидиановый осколок",
            Self::AetherLens => "Эфирная линза",
            Self::CrimsonFang => "Багровый клык",
            Self::RunicPlate => "Руническая броня",
            Self::GaleBoots => "Сапоги шквала",
            Self::StarlightOrb => "Сфера звёзд",
            Self::VenomVial => "Сосуд яда",
            Self::AstralCompass => "Астральный компас",
            Self::IronHeart => "Железное сердце",
            Self::SunfireCore => "Ядро солнечного огня",
            Self::ShadowCloak => "Плащ теней",
            Self::ArcaneTome => "Тайный фолиант",
            Self::TitanCrest => "Герб титана",
            Self::DawnPrism => "Призма рассвета",
            Self::DuskSigil => "Печать заката",
            Self::MagmaHeart => "Сердце магмы",
            Self::GlacierShard => "Осколок ледника",
            Self::TempestBell => "Колокол бури",
            Self::VoidKey => "Ключ пустоты",
            Self::GoldenIdol => "Золотой идол",
            Self::BloodRuby => "Кровавый рубин",
            Self::EmeraldLeaf => "Изумрудный лист",
            Self::SapphireEye => "Сапфировый глаз",
            Self::IronBuckler => "Железный щиток",
            Self::ZephyrPlume => "Перо зефира",
            Self::ChronoHourglass => "Песочные часы",
            Self::SolarCrown => "Солнечная корона",
            Self::AbyssalPearl => "Жемчужина бездны",
            Self::RunicStone => "Рунический камень",
            Self::SparkCoil => "Искровая катушка",
            Self::VenomFang => "Ядовитый клык",
            Self::MagnetCore => "Магнитное ядро",
            Self::StarlightShard => "Звёздный осколок",
            Self::TitanSigil => "Печать титана",
            Self::PhoenixFeather => "Перо феникса",
            Self::ShadowOrb => "Сфера тени",
            Self::ArcaneChalice => "Тайный кубок",
            Self::ObsidianRing => "Обсидиановое кольцо",
            Self::FrostSigil => "Ледяная печать",
            Self::ThunderCore => "Грозовое ядро",
            Self::AetherCrown => "Корона эфира",
            Self::SolarScarab => "Солнечный скарабей",
            Self::AstralHeart => "Астральное сердце",
            Self::SolarisSigilV2 => "Солярис сигил",
            Self::SolarisCoreV2 => "Солярис ядро",
            Self::SolarisShardV2 => "Солярис осколок",
            Self::SolarisTotemV2 => "Солярис тотем",
            Self::SolarisReliquaryV2 => "Солярис реликварий",
            Self::SolarisOrbV2 => "Солярис сфера",
            Self::SolarisTalismanV2 => "Солярис талисман",
            Self::SolarisBeaconV2 => "Солярис маяк",
            Self::SolarisChaliceV2 => "Солярис кубок",
            Self::SolarisMirrorV2 => "Солярис зеркало",
            Self::SolarisCompassV2 => "Солярис компас",
            Self::SolarisLanternV2 => "Солярис фонарь",
            Self::SolarisSealV2 => "Солярис печать",
            Self::SolarisIdolV2 => "Солярис идол",
            Self::SolarisMedallionV2 => "Солярис медальон",
            Self::VoidbornSigilV2 => "Пустотный сигил",
            Self::VoidbornCoreV2 => "Пустотный ядро",
            Self::VoidbornShardV2 => "Пустотный осколок",
            Self::VoidbornTotemV2 => "Пустотный тотем",
            Self::VoidbornReliquaryV2 => "Пустотный реликварий",
            Self::VoidbornOrbV2 => "Пустотный сфера",
            Self::VoidbornTalismanV2 => "Пустотный талисман",
            Self::VoidbornBeaconV2 => "Пустотный маяк",
            Self::VoidbornChaliceV2 => "Пустотный кубок",
            Self::VoidbornMirrorV2 => "Пустотный зеркало",
            Self::VoidbornCompassV2 => "Пустотный компас",
            Self::VoidbornLanternV2 => "Пустотный фонарь",
            Self::VoidbornSealV2 => "Пустотный печать",
            Self::VoidbornIdolV2 => "Пустотный идол",
            Self::VoidbornMedallionV2 => "Пустотный медальон",
            Self::ChronoSigilV2 => "Хроно сигил",
            Self::ChronoCoreV2 => "Хроно ядро",
            Self::ChronoShardV2 => "Хроно осколок",
            Self::ChronoTotemV2 => "Хроно тотем",
            Self::ChronoReliquaryV2 => "Хроно реликварий",
            Self::ChronoOrbV2 => "Хроно сфера",
            Self::ChronoTalismanV2 => "Хроно талисман",
            Self::ChronoBeaconV2 => "Хроно маяк",
            Self::ChronoChaliceV2 => "Хроно кубок",
            Self::ChronoMirrorV2 => "Хроно зеркало",
            Self::ChronoCompassV2 => "Хроно компас",
            Self::ChronoLanternV2 => "Хроно фонарь",
            Self::ChronoSealV2 => "Хроно печать",
            Self::ChronoIdolV2 => "Хроно идол",
            Self::ChronoMedallionV2 => "Хроно медальон",
            Self::StormSigilV2 => "Грозовой сигил",
            Self::StormCoreV2 => "Грозовой ядро",
            Self::StormShardV2 => "Грозовой осколок",
            Self::StormTotemV2 => "Грозовой тотем",
            Self::StormReliquaryV2 => "Грозовой реликварий",
            Self::StormOrbV2 => "Грозовой сфера",
            Self::StormTalismanV2 => "Грозовой талисман",
            Self::StormBeaconV2 => "Грозовой маяк",
            Self::StormChaliceV2 => "Грозовой кубок",
            Self::StormMirrorV2 => "Грозовой зеркало",
            Self::StormCompassV2 => "Грозовой компас",
            Self::StormLanternV2 => "Грозовой фонарь",
            Self::StormSealV2 => "Грозовой печать",
            Self::StormIdolV2 => "Грозовой идол",
            Self::StormMedallionV2 => "Грозовой медальон",
            Self::FrostSigilV2 => "Ледяной сигил",
            Self::FrostCoreV2 => "Ледяной ядро",
            Self::FrostShardV2 => "Ледяной осколок",
            Self::FrostTotemV2 => "Ледяной тотем",
            Self::FrostReliquaryV2 => "Ледяной реликварий",
            Self::FrostOrbV2 => "Ледяной сфера",
            Self::FrostTalismanV2 => "Ледяной талисман",
            Self::FrostBeaconV2 => "Ледяной маяк",
            Self::FrostChaliceV2 => "Ледяной кубок",
            Self::FrostMirrorV2 => "Ледяной зеркало",
            Self::FrostCompassV2 => "Ледяной компас",
            Self::FrostLanternV2 => "Ледяной фонарь",
            Self::FrostSealV2 => "Ледяной печать",
            Self::FrostIdolV2 => "Ледяной идол",
            Self::FrostMedallionV2 => "Ледяной медальон",
            Self::EmberSigilV2 => "Пылающий сигил",
            Self::EmberCoreV2 => "Пылающий ядро",
            Self::EmberShardV2 => "Пылающий осколок",
            Self::EmberTotemV2 => "Пылающий тотем",
            Self::EmberReliquaryV2 => "Пылающий реликварий",
            Self::EmberOrbV2 => "Пылающий сфера",
            Self::EmberTalismanV2 => "Пылающий талисман",
            Self::EmberBeaconV2 => "Пылающий маяк",
            Self::EmberChaliceV2 => "Пылающий кубок",
            Self::EmberMirrorV2 => "Пылающий зеркало",
            Self::EmberCompassV2 => "Пылающий компас",
            Self::EmberLanternV2 => "Пылающий фонарь",
            Self::EmberSealV2 => "Пылающий печать",
            Self::EmberIdolV2 => "Пылающий идол",
            Self::EmberMedallionV2 => "Пылающий медальон",
            Self::VerdantSigilV2 => "Изумрудный сигил",
            Self::VerdantCoreV2 => "Изумрудный ядро",
            Self::VerdantShardV2 => "Изумрудный осколок",
            Self::VerdantTotemV2 => "Изумрудный тотем",
            Self::VerdantReliquaryV2 => "Изумрудный реликварий",
            Self::VerdantOrbV2 => "Изумрудный сфера",
            Self::VerdantTalismanV2 => "Изумрудный талисман",
            Self::VerdantBeaconV2 => "Изумрудный маяк",
            Self::VerdantChaliceV2 => "Изумрудный кубок",
            Self::VerdantMirrorV2 => "Изумрудный зеркало",
            Self::VerdantCompassV2 => "Изумрудный компас",
            Self::VerdantLanternV2 => "Изумрудный фонарь",
            Self::VerdantSealV2 => "Изумрудный печать",
            Self::VerdantIdolV2 => "Изумрудный идол",
            Self::VerdantMedallionV2 => "Изумрудный медальон",
            Self::ObsidianSigilV2 => "Обсидиановый сигил",
            Self::ObsidianCoreV2 => "Обсидиановый ядро",
            Self::ObsidianShardV2 => "Обсидиановый осколок",
            Self::ObsidianTotemV2 => "Обсидиановый тотем",
            Self::ObsidianReliquaryV2 => "Обсидиановый реликварий",
            Self::ObsidianOrbV2 => "Обсидиановый сфера",
            Self::ObsidianTalismanV2 => "Обсидиановый талисман",
            Self::ObsidianBeaconV2 => "Обсидиановый маяк",
            Self::ObsidianChaliceV2 => "Обсидиановый кубок",
            Self::ObsidianMirrorV2 => "Обсидиановый зеркало",
            Self::ObsidianCompassV2 => "Обсидиановый компас",
            Self::ObsidianLanternV2 => "Обсидиановый фонарь",
            Self::ObsidianSealV2 => "Обсидиановый печать",
            Self::ObsidianIdolV2 => "Обсидиановый идол",
            Self::ObsidianMedallionV2 => "Обсидиановый медальон",
            Self::AstralSigilV2 => "Астральный сигил",
            Self::AstralCoreV2 => "Астральный ядро",
            Self::AstralShardV2 => "Астральный осколок",
            Self::AstralTotemV2 => "Астральный тотем",
            Self::AstralReliquaryV2 => "Астральный реликварий",
            Self::AstralOrbV2 => "Астральный сфера",
            Self::AstralTalismanV2 => "Астральный талисман",
            Self::AstralBeaconV2 => "Астральный маяк",
            Self::AstralChaliceV2 => "Астральный кубок",
            Self::AstralMirrorV2 => "Астральный зеркало",
            Self::AstralCompassV2 => "Астральный компас",
            Self::AstralLanternV2 => "Астральный фонарь",
            Self::AstralSealV2 => "Астральный печать",
            Self::AstralIdolV2 => "Астральный идол",
            Self::AstralMedallionV2 => "Астральный медальон",
            Self::AetherSigilV2 => "Эфирный сигил",
            Self::AetherCoreV2 => "Эфирный ядро",
            Self::AetherShardV2 => "Эфирный осколок",
            Self::AetherTotemV2 => "Эфирный тотем",
            Self::AetherReliquaryV2 => "Эфирный реликварий",
            Self::AetherOrbV2 => "Эфирный сфера",
            Self::AetherTalismanV2 => "Эфирный талисман",
            Self::AetherBeaconV2 => "Эфирный маяк",
            Self::AetherChaliceV2 => "Эфирный кубок",
            Self::AetherMirrorV2 => "Эфирный зеркало",
            Self::AetherCompassV2 => "Эфирный компас",
            Self::AetherLanternV2 => "Эфирный фонарь",
            Self::AetherSealV2 => "Эфирный печать",
            Self::AetherIdolV2 => "Эфирный идол",
            Self::AetherMedallionV2 => "Эфирный медальон",
            Self::AbyssalSigilV2 => "Бездны сигил",
            Self::AbyssalCoreV2 => "Бездны ядро",
            Self::AbyssalShardV2 => "Бездны осколок",
            Self::AbyssalTotemV2 => "Бездны тотем",
            Self::AbyssalReliquaryV2 => "Бездны реликварий",
            Self::AbyssalOrbV2 => "Бездны сфера",
            Self::AbyssalTalismanV2 => "Бездны талисман",
            Self::AbyssalBeaconV2 => "Бездны маяк",
            Self::AbyssalChaliceV2 => "Бездны кубок",
            Self::AbyssalMirrorV2 => "Бездны зеркало",
            Self::AbyssalCompassV2 => "Бездны компас",
            Self::AbyssalLanternV2 => "Бездны фонарь",
            Self::AbyssalSealV2 => "Бездны печать",
            Self::AbyssalIdolV2 => "Бездны идол",
            Self::AbyssalMedallionV2 => "Бездны медальон",
            Self::RadiantSigilV2 => "Лучистый сигил",
            Self::RadiantCoreV2 => "Лучистый ядро",
            Self::RadiantShardV2 => "Лучистый осколок",
            Self::RadiantTotemV2 => "Лучистый тотем",
            Self::RadiantReliquaryV2 => "Лучистый реликварий",
            Self::RadiantOrbV2 => "Лучистый сфера",
            Self::RadiantTalismanV2 => "Лучистый талисман",
            Self::RadiantBeaconV2 => "Лучистый маяк",
            Self::RadiantChaliceV2 => "Лучистый кубок",
            Self::RadiantMirrorV2 => "Лучистый зеркало",
            Self::RadiantCompassV2 => "Лучистый компас",
            Self::RadiantLanternV2 => "Лучистый фонарь",
            Self::RadiantSealV2 => "Лучистый печать",
            Self::RadiantIdolV2 => "Лучистый идол",
            Self::RadiantMedallionV2 => "Лучистый медальон",
            Self::RunicSigilV2 => "Рунический сигил",
            Self::RunicCoreV2 => "Рунический ядро",
            Self::RunicShardV2 => "Рунический осколок",
            Self::RunicTotemV2 => "Рунический тотем",
            Self::RunicReliquaryV2 => "Рунический реликварий",
            Self::RunicOrbV2 => "Рунический сфера",
            Self::RunicTalismanV2 => "Рунический талисман",
            Self::RunicBeaconV2 => "Рунический маяк",
            Self::RunicChaliceV2 => "Рунический кубок",
            Self::RunicMirrorV2 => "Рунический зеркало",
            Self::RunicCompassV2 => "Рунический компас",
            Self::RunicLanternV2 => "Рунический фонарь",
            Self::RunicSealV2 => "Рунический печать",
            Self::RunicIdolV2 => "Рунический идол",
            Self::RunicMedallionV2 => "Рунический медальон",
            Self::PrimalSigilV2 => "Первородный сигил",
            Self::PrimalCoreV2 => "Первородный ядро",
            Self::PrimalShardV2 => "Первородный осколок",
            Self::PrimalTotemV2 => "Первородный тотем",
            Self::PrimalReliquaryV2 => "Первородный реликварий",
            Self::PrimalOrbV2 => "Первородный сфера",
            Self::PrimalTalismanV2 => "Первородный талисман",
            Self::PrimalBeaconV2 => "Первородный маяк",
            Self::PrimalChaliceV2 => "Первородный кубок",
            Self::PrimalMirrorV2 => "Первородный зеркало",
            Self::PrimalCompassV2 => "Первородный компас",
            Self::PrimalLanternV2 => "Первородный фонарь",
            Self::PrimalSealV2 => "Первородный печать",
            Self::PrimalIdolV2 => "Первородный идол",
            Self::PrimalMedallionV2 => "Первородный медальон",
            Self::ApexSigilV2 => "Вершинный сигил",
            Self::ApexCoreV2 => "Вершинный ядро",
            Self::ApexShardV2 => "Вершинный осколок",
            Self::ApexTotemV2 => "Вершинный тотем",
            Self::ApexReliquaryV2 => "Вершинный реликварий",
            Self::ApexOrbV2 => "Вершинный сфера",
            Self::ApexTalismanV2 => "Вершинный талисман",
            Self::ApexBeaconV2 => "Вершинный маяк",
            Self::ApexChaliceV2 => "Вершинный кубок",
            Self::ApexMirrorV2 => "Вершинный зеркало",
            Self::ApexCompassV2 => "Вершинный компас",
            Self::ApexLanternV2 => "Вершинный фонарь",
            Self::ApexSealV2 => "Вершинный печать",
            Self::ApexIdolV2 => "Вершинный идол",
            Self::ApexMedallionV2 => "Вершинный медальон",
            Self::CrimsonSigilV2 => "Багровый сигил",
            Self::CrimsonCoreV2 => "Багровый ядро",
            Self::CrimsonShardV2 => "Багровый осколок",
            Self::CrimsonTotemV2 => "Багровый тотем",
            Self::CrimsonReliquaryV2 => "Багровый реликварий",
            Self::CrimsonOrbV2 => "Багровый сфера",
            Self::CrimsonTalismanV2 => "Багровый талисман",
            Self::CrimsonBeaconV2 => "Багровый маяк",
            Self::CrimsonChaliceV2 => "Багровый кубок",
            Self::CrimsonMirrorV2 => "Багровый зеркало",
            Self::CrimsonCompassV2 => "Багровый компас",
            Self::CrimsonLanternV2 => "Багровый фонарь",
            Self::CrimsonSealV2 => "Багровый печать",
            Self::CrimsonIdolV2 => "Багровый идол",
            Self::CrimsonMedallionV2 => "Багровый медальон",
            Self::LunarSigilV2 => "Лунный сигил",
            Self::LunarCoreV2 => "Лунный ядро",
            Self::LunarShardV2 => "Лунный осколок",
            Self::LunarTotemV2 => "Лунный тотем",
            Self::LunarReliquaryV2 => "Лунный реликварий",
            Self::LunarOrbV2 => "Лунный сфера",
            Self::LunarTalismanV2 => "Лунный талисман",
            Self::LunarBeaconV2 => "Лунный маяк",
            Self::LunarChaliceV2 => "Лунный кубок",
            Self::LunarMirrorV2 => "Лунный зеркало",
            Self::LunarCompassV2 => "Лунный компас",
            Self::LunarLanternV2 => "Лунный фонарь",
            Self::LunarSealV2 => "Лунный печать",
            Self::LunarIdolV2 => "Лунный идол",
            Self::LunarMedallionV2 => "Лунный медальон",
            Self::SpectralSigilV2 => "Призрачный сигил",
            Self::SpectralCoreV2 => "Призрачный ядро",
            Self::SpectralShardV2 => "Призрачный осколок",
            Self::SpectralTotemV2 => "Призрачный тотем",
            Self::SpectralReliquaryV2 => "Призрачный реликварий",
            Self::SpectralOrbV2 => "Призрачный сфера",
            Self::SpectralTalismanV2 => "Призрачный талисман",
            Self::SpectralBeaconV2 => "Призрачный маяк",
            Self::SpectralChaliceV2 => "Призрачный кубок",
            Self::SpectralMirrorV2 => "Призрачный зеркало",
            Self::SpectralCompassV2 => "Призрачный компас",
            Self::SpectralLanternV2 => "Призрачный фонарь",
            Self::SpectralSealV2 => "Призрачный печать",
            Self::SpectralIdolV2 => "Призрачный идол",
            Self::SpectralMedallionV2 => "Призрачный медальон",
            Self::TitanSigilV2 => "Титанический сигил",
            Self::TitanCoreV2 => "Титанический ядро",
            Self::TitanShardV2 => "Титанический осколок",
            Self::TitanTotemV2 => "Титанический тотем",
            Self::TitanReliquaryV2 => "Титанический реликварий",
            Self::TitanOrbV2 => "Титанический сфера",
            Self::TitanTalismanV2 => "Титанический талисман",
            Self::TitanBeaconV2 => "Титанический маяк",
            Self::TitanChaliceV2 => "Титанический кубок",
            Self::TitanMirrorV2 => "Титанический зеркало",
            Self::TitanCompassV2 => "Титанический компас",
            Self::TitanLanternV2 => "Титанический фонарь",
            Self::TitanSealV2 => "Титанический печать",
            Self::TitanIdolV2 => "Титанический идол",
            Self::TitanMedallionV2 => "Титанический медальон",
            Self::NexusSigilV2 => "Нексусный сигил",
            Self::NexusCoreV2 => "Нексусный ядро",
            Self::NexusShardV2 => "Нексусный осколок",
            Self::NexusTotemV2 => "Нексусный тотем",
            Self::NexusReliquaryV2 => "Нексусный реликварий",
            Self::NexusOrbV2 => "Нексусный сфера",
            Self::NexusTalismanV2 => "Нексусный талисман",
            Self::NexusBeaconV2 => "Нексусный маяк",
            Self::NexusChaliceV2 => "Нексусный кубок",
            Self::NexusMirrorV2 => "Нексусный зеркало",
            Self::NexusCompassV2 => "Нексусный компас",
            Self::NexusLanternV2 => "Нексусный фонарь",
            Self::NexusSealV2 => "Нексусный печать",
            Self::NexusIdolV2 => "Нексусный идол",
            Self::NexusMedallionV2 => "Нексусный медальон",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::EmberCore => "+14% мощи, но -8% максимального HP",
            Self::BastionSigil => "+2 брони, но -10% скорости",
            Self::ChronoGear => "-9% перезарядки, но -10% жадности",
            Self::BloodChalice => "+0.8 HP/с, но -10 максимального HP",
            Self::HuntersLens => "+8% крит. шанса, но -15% магнита",
            Self::WindFeather => "+28 скорости, но -1 брони",
            Self::FortuneDie => "+18% удачи, но -6% мощи",
            Self::CollectorsBell => "+35% магнита и +10% жадности, но +6% перезарядки",
            Self::TitanHeart => "+28 максимального HP, но -12 скорости",
            Self::VoidPrism => "+18% площади, но +8% перезарядки",
            Self::GoldScarab => "+28% жадности, но -8% мощи",
            Self::EchoCrown => "+5% мощи, +5% крит. шанса и +8% удачи",
            Self::LeviathanScale => "+24 максимального HP и +1 броня, но -8% скорости",
            Self::PhoenixAsh => "+1 HP/с и +12% мощи, но -12 максимального HP",
            Self::RiftCompass => "+16% площади и +12% магнита, но +6% перезарядки",
            Self::BloodMoonIdol => "+12% крит. шанса и +14% скорости, но -10% жадности",
            Self::PrismaticShard => "+10% площади и +6% крит. шанса, но -6% жадности",
            Self::StormCapacitor => "-8% перезарядки и +14 скорости, но -8 максимального HP",
            Self::ChronoPendulum => "-6% перезарядки и +8% удачи, но -5% мощи",
            Self::SolarAegis => "+1,5 брони, +0,5 HP/с и +12 HP, но -8 скорости",
            Self::VoidHeart => "+16% площади и +10% мощи, но -10 макс. HP",
            Self::ThunderEmblem => "+10% крит. шанса и -5% перезарядки, но -1 броня",
            Self::FrostCrystal => "+1,2 брони и +12% площади, но -6 скорости",
            Self::ObsidianShard => "+15% мощи и +0,8 брони, но -8% удачи",
            Self::AetherLens => "+12% площади и +6% крит. шанса, но -6% жадности",
            Self::CrimsonFang => "+14% мощи и +0,4 HP/с, но -12 макс. HP",
            Self::RunicPlate => "+2 брони и +16 макс. HP, но -10 скорости",
            Self::GaleBoots => "+24 скорости и -4% перезарядки, но -1 броня",
            Self::StarlightOrb => "+14% удачи и +10% площади, но -5% мощи",
            Self::VenomVial => "+10% крит. шанса и +8% мощи, но -10 макс. HP",
            Self::AstralCompass => "+25% магнита и +12% удачи, но +5% перезарядки",
            Self::IronHeart => "+32 макс. HP и +1,2 брони, но -12 скорости",
            Self::SunfireCore => "+16% мощи и +10% площади, но -1 броня",
            Self::ShadowCloak => "+18 скорости и +8% крит. шанса, но -8 макс. HP",
            Self::ArcaneTome => "-8% перезарядки и +12% удачи, но -8% жадности",
            Self::TitanCrest => "+20 макс. HP, +1 броня и +6% мощи, но -10 скорости",
            Self::DawnPrism => "+10% мощи и +10% удачи, но -8 макс. HP",
            Self::DuskSigil => "+1,5 брони и +8% крита, но -10 скорости",
            Self::MagmaHeart => "+16% мощи и +0,5 HP/с, но -1 броня",
            Self::GlacierShard => "+2 брони и +14% площади, но -12 скорости",
            Self::TempestBell => "-7% перезарядки и +18 скорости, но -10 макс. HP",
            Self::VoidKey => "+18% площади и +10% удачи, но +5% перезарядки",
            Self::GoldenIdol => "+24% жадности и +12% удачи, но -8% мощи",
            Self::BloodRuby => "+12% крита и +12% мощи, но -14 макс. HP",
            Self::EmeraldLeaf => "+0,9 HP/с и +20% магнита, но -6% мощи",
            Self::SapphireEye => "-6% перезарядки и +12% площади, но -8% жадности",
            Self::IronBuckler => "+2,2 брони и +18 макс. HP, но -14 скорости",
            Self::ZephyrPlume => "+28 скорости и +8% крита, но -1 броня",
            Self::ChronoHourglass => "-9% перезарядки и +10% удачи, но -8% мощи",
            Self::SolarCrown => "+14% мощи и +14% жадности, но -10 макс. HP",
            Self::AbyssalPearl => "+16% площади и +10% крита, но -10% жадности",
            Self::RunicStone => "+1,8 брони и +0,6 HP/с, но -8 скорости",
            Self::SparkCoil => "-7% перезарядки и +14 скорости, но -8 макс. HP",
            Self::VenomFang => "+14% мощи и +8% крита, но -12 макс. HP",
            Self::MagnetCore => "+40% магнита и +12% жадности, но +4% перезарядки",
            Self::StarlightShard => "+14% удачи и +12% крита, но -10% жадности",
            Self::TitanSigil => "+36 макс. HP и +1,5 брони, но -14 скорости",
            Self::PhoenixFeather => "+1,1 HP/с и +10% мощи, но -12 макс. HP",
            Self::ShadowOrb => "+16 скорости и +12% крита, но -1 броня",
            Self::ArcaneChalice => "-8% перезарядки и +0,6 HP/с, но -8% мощи",
            Self::ObsidianRing => "+15% мощи и +1 броня, но -10 скорости",
            Self::FrostSigil => "+16% площади и +1,5 брони, но -10 скорости",
            Self::ThunderCore => "-8% перезарядки и +12% мощи, но -12 макс. HP",
            Self::AetherCrown => "+14% площади и +14% удачи, но -8% мощи",
            Self::SolarScarab => "+26% жадности и +10% мощи, но -10 макс. HP",
            Self::AstralHeart => "+28 макс. HP и -6% перезарядки, но -10 скорости",
            Self::SolarisSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::SolarisCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::SolarisShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::SolarisTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::SolarisReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::SolarisOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::SolarisTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::SolarisBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::SolarisChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::SolarisMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::SolarisCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::SolarisLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::SolarisSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::SolarisIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::SolarisMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::VoidbornSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::VoidbornCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::VoidbornShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::VoidbornTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::VoidbornReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::VoidbornOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::VoidbornTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::VoidbornBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::VoidbornChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::VoidbornMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::VoidbornCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::VoidbornLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::VoidbornSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::VoidbornIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::VoidbornMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::ChronoSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::ChronoCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::ChronoShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::ChronoTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::ChronoReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::ChronoOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::ChronoTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::ChronoBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::ChronoChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::ChronoMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::ChronoCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::ChronoLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::ChronoSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::ChronoIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::ChronoMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::StormSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::StormCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::StormShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::StormTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::StormReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::StormOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::StormTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::StormBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::StormChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::StormMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::StormCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::StormLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::StormSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::StormIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::StormMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::FrostSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::FrostCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::FrostShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::FrostTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::FrostReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::FrostOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::FrostTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::FrostBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::FrostChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::FrostMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::FrostCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::FrostLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::FrostSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::FrostIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::FrostMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::EmberSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::EmberCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::EmberShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::EmberTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::EmberReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::EmberOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::EmberTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::EmberBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::EmberChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::EmberMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::EmberCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::EmberLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::EmberSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::EmberIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::EmberMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::VerdantSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::VerdantCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::VerdantShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::VerdantTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::VerdantReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::VerdantOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::VerdantTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::VerdantBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::VerdantChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::VerdantMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::VerdantCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::VerdantLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::VerdantSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::VerdantIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::VerdantMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::ObsidianSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::ObsidianCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::ObsidianShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::ObsidianTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::ObsidianReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::ObsidianOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::ObsidianTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::ObsidianBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::ObsidianChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::ObsidianMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::ObsidianCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::ObsidianLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::ObsidianSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::ObsidianIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::ObsidianMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::AstralSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::AstralCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::AstralShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::AstralTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::AstralReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::AstralOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::AstralTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::AstralBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::AstralChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::AstralMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::AstralCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::AstralLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::AstralSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::AstralIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::AstralMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::AetherSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::AetherCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::AetherShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::AetherTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::AetherReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::AetherOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::AetherTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::AetherBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::AetherChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::AetherMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::AetherCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::AetherLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::AetherSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::AetherIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::AetherMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::AbyssalSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::AbyssalCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::AbyssalShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::AbyssalTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::AbyssalReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::AbyssalOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::AbyssalTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::AbyssalBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::AbyssalChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::AbyssalMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::AbyssalCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::AbyssalLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::AbyssalSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::AbyssalIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::AbyssalMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::RadiantSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::RadiantCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::RadiantShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::RadiantTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::RadiantReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::RadiantOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::RadiantTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::RadiantBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::RadiantChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::RadiantMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::RadiantCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::RadiantLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::RadiantSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::RadiantIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::RadiantMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::RunicSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::RunicCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::RunicShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::RunicTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::RunicReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::RunicOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::RunicTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::RunicBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::RunicChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::RunicMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::RunicCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::RunicLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::RunicSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::RunicIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::RunicMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::PrimalSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::PrimalCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::PrimalShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::PrimalTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::PrimalReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::PrimalOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::PrimalTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::PrimalBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::PrimalChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::PrimalMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::PrimalCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::PrimalLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::PrimalSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::PrimalIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::PrimalMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::ApexSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::ApexCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::ApexShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::ApexTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::ApexReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::ApexOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::ApexTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::ApexBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::ApexChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::ApexMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::ApexCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::ApexLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::ApexSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::ApexIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::ApexMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::CrimsonSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::CrimsonCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::CrimsonShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::CrimsonTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::CrimsonReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::CrimsonOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::CrimsonTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::CrimsonBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::CrimsonChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::CrimsonMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::CrimsonCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::CrimsonLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::CrimsonSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::CrimsonIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::CrimsonMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::LunarSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::LunarCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::LunarShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::LunarTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::LunarReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::LunarOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::LunarTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::LunarBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::LunarChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::LunarMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::LunarCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::LunarLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::LunarSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::LunarIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::LunarMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::SpectralSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::SpectralCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::SpectralShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::SpectralTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::SpectralReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::SpectralOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::SpectralTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::SpectralBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::SpectralChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::SpectralMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::SpectralCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::SpectralLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::SpectralSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::SpectralIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::SpectralMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::TitanSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::TitanCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::TitanShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::TitanTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::TitanReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::TitanOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::TitanTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::TitanBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::TitanChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::TitanMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::TitanCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::TitanLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::TitanSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::TitanIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::TitanMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::NexusSigilV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::NexusCoreV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::NexusShardV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::NexusTotemV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::NexusReliquaryV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::NexusOrbV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::NexusTalismanV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::NexusBeaconV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::NexusChaliceV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::NexusMirrorV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
            Self::NexusCompassV2 => "+10% мощи и +5% крита, но -6 макс. HP",
            Self::NexusLanternV2 => "+18 макс. HP и +1,2 брони, но -6 скорости",
            Self::NexusSealV2 => "+18 скорости и -4% перезарядки, но -0,4 HP/с",
            Self::NexusIdolV2 => "+12% площади и +12% удачи, но -5% мощи",
            Self::NexusMedallionV2 => "+18% жадности и +0,8 HP/с, но -8 макс. HP",
        }
    }
    pub fn color(self) -> Rgba {
        match self {
            Self::EmberCore | Self::BloodChalice => Rgba::rgb(248, 113, 113),
            Self::BastionSigil | Self::TitanHeart => Rgba::rgb(148, 163, 184),
            Self::ChronoGear | Self::VoidPrism => Rgba::rgb(167, 139, 250),
            Self::HuntersLens | Self::WindFeather => Rgba::rgb(96, 165, 250),
            Self::FortuneDie | Self::GoldScarab => Rgba::rgb(250, 204, 21),
            Self::CollectorsBell | Self::EchoCrown | Self::PhoenixAsh => Rgba::rgb(74, 222, 128),
            Self::LeviathanScale => Rgba::rgb(34, 211, 238),
            Self::RiftCompass => Rgba::rgb(129, 140, 248),
            Self::BloodMoonIdol => Rgba::rgb(244, 63, 94),
            Self::PrismaticShard => Rgba::rgb(125, 211, 252),
            Self::StormCapacitor => Rgba::rgb(253, 224, 71),
            Self::ChronoPendulum => Rgba::rgb(129, 140, 248),
            Self::SolarAegis => Rgba::rgb(251, 191, 36),
            Self::VoidHeart => Rgba::rgb(168, 85, 247),
            Self::ThunderEmblem => Rgba::rgb(250, 204, 21),
            Self::FrostCrystal => Rgba::rgb(125, 211, 252),
            Self::ObsidianShard => Rgba::rgb(249, 115, 22),
            Self::AetherLens => Rgba::rgb(96, 165, 250),
            Self::CrimsonFang => Rgba::rgb(244, 63, 94),
            Self::RunicPlate => Rgba::rgb(148, 163, 184),
            Self::GaleBoots => Rgba::rgb(56, 189, 248),
            Self::StarlightOrb => Rgba::rgb(192, 132, 252),
            Self::VenomVial => Rgba::rgb(74, 222, 128),
            Self::AstralCompass => Rgba::rgb(129, 140, 248),
            Self::IronHeart => Rgba::rgb(156, 163, 175),
            Self::SunfireCore => Rgba::rgb(251, 146, 60),
            Self::ShadowCloak => Rgba::rgb(100, 116, 139),
            Self::ArcaneTome => Rgba::rgb(167, 139, 250),
            Self::TitanCrest => Rgba::rgb(234, 179, 8),
            Self::DawnPrism => Rgba::rgb(253, 224, 71),
            Self::DuskSigil => Rgba::rgb(244, 114, 182),
            Self::MagmaHeart => Rgba::rgb(239, 68, 68),
            Self::GlacierShard => Rgba::rgb(125, 211, 252),
            Self::TempestBell => Rgba::rgb(56, 189, 248),
            Self::VoidKey => Rgba::rgb(168, 85, 247),
            Self::GoldenIdol => Rgba::rgb(250, 204, 21),
            Self::BloodRuby => Rgba::rgb(225, 29, 72),
            Self::EmeraldLeaf => Rgba::rgb(74, 222, 128),
            Self::SapphireEye => Rgba::rgb(59, 130, 246),
            Self::IronBuckler => Rgba::rgb(148, 163, 184),
            Self::ZephyrPlume => Rgba::rgb(103, 232, 249),
            Self::ChronoHourglass => Rgba::rgb(129, 140, 248),
            Self::SolarCrown => Rgba::rgb(251, 146, 60),
            Self::AbyssalPearl => Rgba::rgb(192, 132, 252),
            Self::RunicStone => Rgba::rgb(156, 163, 175),
            Self::SparkCoil => Rgba::rgb(253, 224, 71),
            Self::VenomFang => Rgba::rgb(34, 197, 94),
            Self::MagnetCore => Rgba::rgb(45, 212, 191),
            Self::StarlightShard => Rgba::rgb(216, 180, 254),
            Self::TitanSigil => Rgba::rgb(234, 179, 8),
            Self::PhoenixFeather => Rgba::rgb(249, 115, 22),
            Self::ShadowOrb => Rgba::rgb(100, 116, 139),
            Self::ArcaneChalice => Rgba::rgb(167, 139, 250),
            Self::ObsidianRing => Rgba::rgb(220, 38, 38),
            Self::FrostSigil => Rgba::rgb(186, 230, 253),
            Self::ThunderCore => Rgba::rgb(250, 204, 21),
            Self::AetherCrown => Rgba::rgb(96, 165, 250),
            Self::SolarScarab => Rgba::rgb(245, 158, 11),
            Self::AstralHeart => Rgba::rgb(129, 140, 248),
            Self::SolarisSigilV2 => Rgba::rgb(236, 176, 40),
            Self::SolarisCoreV2 => Rgba::rgb(243, 187, 40),
            Self::SolarisShardV2 => Rgba::rgb(250, 198, 47),
            Self::SolarisTotemV2 => Rgba::rgb(255, 179, 40),
            Self::SolarisReliquaryV2 => Rgba::rgb(255, 190, 43),
            Self::SolarisOrbV2 => Rgba::rgb(241, 201, 40),
            Self::SolarisTalismanV2 => Rgba::rgb(248, 182, 40),
            Self::SolarisBeaconV2 => Rgba::rgb(255, 193, 40),
            Self::SolarisChaliceV2 => Rgba::rgb(255, 204, 40),
            Self::SolarisMirrorV2 => Rgba::rgb(239, 185, 48),
            Self::SolarisCompassV2 => Rgba::rgb(246, 196, 40),
            Self::SolarisLanternV2 => Rgba::rgb(253, 177, 44),
            Self::SolarisSealV2 => Rgba::rgb(255, 188, 40),
            Self::SolarisIdolV2 => Rgba::rgb(237, 199, 40),
            Self::SolarisMedallionV2 => Rgba::rgb(244, 180, 40),
            Self::VoidbornSigilV2 => Rgba::rgb(124, 77, 231),
            Self::VoidbornCoreV2 => Rgba::rgb(131, 88, 244),
            Self::VoidbornShardV2 => Rgba::rgb(138, 99, 255),
            Self::VoidbornTotemV2 => Rgba::rgb(145, 80, 240),
            Self::VoidbornReliquaryV2 => Rgba::rgb(152, 91, 253),
            Self::VoidbornOrbV2 => Rgba::rgb(129, 102, 236),
            Self::VoidbornTalismanV2 => Rgba::rgb(136, 83, 249),
            Self::VoidbornBeaconV2 => Rgba::rgb(143, 94, 232),
            Self::VoidbornChaliceV2 => Rgba::rgb(150, 105, 245),
            Self::VoidbornMirrorV2 => Rgba::rgb(127, 86, 255),
            Self::VoidbornCompassV2 => Rgba::rgb(134, 97, 241),
            Self::VoidbornLanternV2 => Rgba::rgb(141, 78, 254),
            Self::VoidbornSealV2 => Rgba::rgb(148, 89, 237),
            Self::VoidbornIdolV2 => Rgba::rgb(125, 100, 250),
            Self::VoidbornMedallionV2 => Rgba::rgb(132, 81, 233),
            Self::ChronoSigilV2 => Rgba::rgb(41, 174, 233),
            Self::ChronoCoreV2 => Rgba::rgb(48, 185, 246),
            Self::ChronoShardV2 => Rgba::rgb(55, 196, 255),
            Self::ChronoTotemV2 => Rgba::rgb(62, 177, 242),
            Self::ChronoReliquaryV2 => Rgba::rgb(69, 188, 255),
            Self::ChronoOrbV2 => Rgba::rgb(46, 199, 238),
            Self::ChronoTalismanV2 => Rgba::rgb(53, 180, 251),
            Self::ChronoBeaconV2 => Rgba::rgb(60, 191, 234),
            Self::ChronoChaliceV2 => Rgba::rgb(67, 202, 247),
            Self::ChronoMirrorV2 => Rgba::rgb(44, 183, 255),
            Self::ChronoCompassV2 => Rgba::rgb(51, 194, 243),
            Self::ChronoLanternV2 => Rgba::rgb(58, 175, 255),
            Self::ChronoSealV2 => Rgba::rgb(65, 186, 239),
            Self::ChronoIdolV2 => Rgba::rgb(42, 197, 252),
            Self::ChronoMedallionV2 => Rgba::rgb(49, 178, 235),
            Self::StormSigilV2 => Rgba::rgb(235, 189, 40),
            Self::StormCoreV2 => Rgba::rgb(242, 200, 40),
            Self::StormShardV2 => Rgba::rgb(249, 211, 40),
            Self::StormTotemV2 => Rgba::rgb(255, 192, 40),
            Self::StormReliquaryV2 => Rgba::rgb(255, 203, 40),
            Self::StormOrbV2 => Rgba::rgb(240, 214, 40),
            Self::StormTalismanV2 => Rgba::rgb(247, 195, 40),
            Self::StormBeaconV2 => Rgba::rgb(254, 206, 40),
            Self::StormChaliceV2 => Rgba::rgb(255, 217, 40),
            Self::StormMirrorV2 => Rgba::rgb(238, 198, 40),
            Self::StormCompassV2 => Rgba::rgb(245, 209, 40),
            Self::StormLanternV2 => Rgba::rgb(252, 190, 40),
            Self::StormSealV2 => Rgba::rgb(255, 201, 40),
            Self::StormIdolV2 => Rgba::rgb(236, 212, 40),
            Self::StormMedallionV2 => Rgba::rgb(243, 193, 40),
            Self::FrostSigilV2 => Rgba::rgb(110, 196, 237),
            Self::FrostCoreV2 => Rgba::rgb(117, 207, 250),
            Self::FrostShardV2 => Rgba::rgb(124, 218, 255),
            Self::FrostTotemV2 => Rgba::rgb(131, 199, 246),
            Self::FrostReliquaryV2 => Rgba::rgb(138, 210, 255),
            Self::FrostOrbV2 => Rgba::rgb(115, 221, 242),
            Self::FrostTalismanV2 => Rgba::rgb(122, 202, 255),
            Self::FrostBeaconV2 => Rgba::rgb(129, 213, 238),
            Self::FrostChaliceV2 => Rgba::rgb(136, 224, 251),
            Self::FrostMirrorV2 => Rgba::rgb(113, 205, 255),
            Self::FrostCompassV2 => Rgba::rgb(120, 216, 247),
            Self::FrostLanternV2 => Rgba::rgb(127, 197, 255),
            Self::FrostSealV2 => Rgba::rgb(134, 208, 243),
            Self::FrostIdolV2 => Rgba::rgb(111, 219, 255),
            Self::FrostMedallionV2 => Rgba::rgb(118, 200, 239),
            Self::EmberSigilV2 => Rgba::rgb(234, 100, 40),
            Self::EmberCoreV2 => Rgba::rgb(241, 111, 40),
            Self::EmberShardV2 => Rgba::rgb(248, 122, 40),
            Self::EmberTotemV2 => Rgba::rgb(255, 103, 40),
            Self::EmberReliquaryV2 => Rgba::rgb(255, 114, 40),
            Self::EmberOrbV2 => Rgba::rgb(239, 125, 40),
            Self::EmberTalismanV2 => Rgba::rgb(246, 106, 40),
            Self::EmberBeaconV2 => Rgba::rgb(253, 117, 40),
            Self::EmberChaliceV2 => Rgba::rgb(255, 128, 40),
            Self::EmberMirrorV2 => Rgba::rgb(237, 109, 40),
            Self::EmberCompassV2 => Rgba::rgb(244, 120, 40),
            Self::EmberLanternV2 => Rgba::rgb(251, 101, 40),
            Self::EmberSealV2 => Rgba::rgb(255, 112, 40),
            Self::EmberIdolV2 => Rgba::rgb(235, 123, 40),
            Self::EmberMedallionV2 => Rgba::rgb(242, 104, 40),
            Self::VerdantSigilV2 => Rgba::rgb(40, 182, 79),
            Self::VerdantCoreV2 => Rgba::rgb(40, 193, 92),
            Self::VerdantShardV2 => Rgba::rgb(40, 204, 105),
            Self::VerdantTotemV2 => Rgba::rgb(40, 185, 88),
            Self::VerdantReliquaryV2 => Rgba::rgb(47, 196, 101),
            Self::VerdantOrbV2 => Rgba::rgb(40, 207, 84),
            Self::VerdantTalismanV2 => Rgba::rgb(40, 188, 97),
            Self::VerdantBeaconV2 => Rgba::rgb(40, 199, 80),
            Self::VerdantChaliceV2 => Rgba::rgb(45, 210, 93),
            Self::VerdantMirrorV2 => Rgba::rgb(40, 191, 106),
            Self::VerdantCompassV2 => Rgba::rgb(40, 202, 89),
            Self::VerdantLanternV2 => Rgba::rgb(40, 183, 102),
            Self::VerdantSealV2 => Rgba::rgb(43, 194, 85),
            Self::VerdantIdolV2 => Rgba::rgb(40, 205, 98),
            Self::VerdantMedallionV2 => Rgba::rgb(40, 186, 81),
            Self::ObsidianSigilV2 => Rgba::rgb(133, 148, 169),
            Self::ObsidianCoreV2 => Rgba::rgb(140, 159, 182),
            Self::ObsidianShardV2 => Rgba::rgb(147, 170, 195),
            Self::ObsidianTotemV2 => Rgba::rgb(154, 151, 178),
            Self::ObsidianReliquaryV2 => Rgba::rgb(161, 162, 191),
            Self::ObsidianOrbV2 => Rgba::rgb(138, 173, 174),
            Self::ObsidianTalismanV2 => Rgba::rgb(145, 154, 187),
            Self::ObsidianBeaconV2 => Rgba::rgb(152, 165, 170),
            Self::ObsidianChaliceV2 => Rgba::rgb(159, 176, 183),
            Self::ObsidianMirrorV2 => Rgba::rgb(136, 157, 196),
            Self::ObsidianCompassV2 => Rgba::rgb(143, 168, 179),
            Self::ObsidianLanternV2 => Rgba::rgb(150, 149, 192),
            Self::ObsidianSealV2 => Rgba::rgb(157, 160, 175),
            Self::ObsidianIdolV2 => Rgba::rgb(134, 171, 188),
            Self::ObsidianMedallionV2 => Rgba::rgb(141, 152, 171),
            Self::AstralSigilV2 => Rgba::rgb(177, 117, 237),
            Self::AstralCoreV2 => Rgba::rgb(184, 128, 250),
            Self::AstralShardV2 => Rgba::rgb(191, 139, 255),
            Self::AstralTotemV2 => Rgba::rgb(198, 120, 246),
            Self::AstralReliquaryV2 => Rgba::rgb(205, 131, 255),
            Self::AstralOrbV2 => Rgba::rgb(182, 142, 242),
            Self::AstralTalismanV2 => Rgba::rgb(189, 123, 255),
            Self::AstralBeaconV2 => Rgba::rgb(196, 134, 238),
            Self::AstralChaliceV2 => Rgba::rgb(203, 145, 251),
            Self::AstralMirrorV2 => Rgba::rgb(180, 126, 255),
            Self::AstralCompassV2 => Rgba::rgb(187, 137, 247),
            Self::AstralLanternV2 => Rgba::rgb(194, 118, 255),
            Self::AstralSealV2 => Rgba::rgb(201, 129, 243),
            Self::AstralIdolV2 => Rgba::rgb(178, 140, 255),
            Self::AstralMedallionV2 => Rgba::rgb(185, 121, 239),
            Self::AetherSigilV2 => Rgba::rgb(81, 150, 235),
            Self::AetherCoreV2 => Rgba::rgb(88, 161, 248),
            Self::AetherShardV2 => Rgba::rgb(95, 172, 255),
            Self::AetherTotemV2 => Rgba::rgb(102, 153, 244),
            Self::AetherReliquaryV2 => Rgba::rgb(109, 164, 255),
            Self::AetherOrbV2 => Rgba::rgb(86, 175, 240),
            Self::AetherTalismanV2 => Rgba::rgb(93, 156, 253),
            Self::AetherBeaconV2 => Rgba::rgb(100, 167, 236),
            Self::AetherChaliceV2 => Rgba::rgb(107, 178, 249),
            Self::AetherMirrorV2 => Rgba::rgb(84, 159, 255),
            Self::AetherCompassV2 => Rgba::rgb(91, 170, 245),
            Self::AetherLanternV2 => Rgba::rgb(98, 151, 255),
            Self::AetherSealV2 => Rgba::rgb(105, 162, 241),
            Self::AetherIdolV2 => Rgba::rgb(82, 173, 254),
            Self::AetherMedallionV2 => Rgba::rgb(89, 154, 237),
            Self::AbyssalSigilV2 => Rgba::rgb(109, 43, 222),
            Self::AbyssalCoreV2 => Rgba::rgb(116, 54, 235),
            Self::AbyssalShardV2 => Rgba::rgb(123, 65, 248),
            Self::AbyssalTotemV2 => Rgba::rgb(130, 46, 231),
            Self::AbyssalReliquaryV2 => Rgba::rgb(137, 57, 244),
            Self::AbyssalOrbV2 => Rgba::rgb(114, 68, 227),
            Self::AbyssalTalismanV2 => Rgba::rgb(121, 49, 240),
            Self::AbyssalBeaconV2 => Rgba::rgb(128, 60, 223),
            Self::AbyssalChaliceV2 => Rgba::rgb(135, 71, 236),
            Self::AbyssalMirrorV2 => Rgba::rgb(112, 52, 249),
            Self::AbyssalCompassV2 => Rgba::rgb(119, 63, 232),
            Self::AbyssalLanternV2 => Rgba::rgb(126, 44, 245),
            Self::AbyssalSealV2 => Rgba::rgb(133, 55, 228),
            Self::AbyssalIdolV2 => Rgba::rgb(110, 66, 241),
            Self::AbyssalMedallionV2 => Rgba::rgb(117, 47, 224),
            Self::RadiantSigilV2 => Rgba::rgb(238, 209, 56),
            Self::RadiantCoreV2 => Rgba::rgb(245, 220, 69),
            Self::RadiantShardV2 => Rgba::rgb(252, 231, 82),
            Self::RadiantTotemV2 => Rgba::rgb(255, 212, 65),
            Self::RadiantReliquaryV2 => Rgba::rgb(255, 223, 78),
            Self::RadiantOrbV2 => Rgba::rgb(243, 234, 61),
            Self::RadiantTalismanV2 => Rgba::rgb(250, 215, 74),
            Self::RadiantBeaconV2 => Rgba::rgb(255, 226, 57),
            Self::RadiantChaliceV2 => Rgba::rgb(255, 237, 70),
            Self::RadiantMirrorV2 => Rgba::rgb(241, 218, 83),
            Self::RadiantCompassV2 => Rgba::rgb(248, 229, 66),
            Self::RadiantLanternV2 => Rgba::rgb(255, 210, 79),
            Self::RadiantSealV2 => Rgba::rgb(255, 221, 62),
            Self::RadiantIdolV2 => Rgba::rgb(239, 232, 75),
            Self::RadiantMedallionV2 => Rgba::rgb(246, 213, 58),
            Self::RunicSigilV2 => Rgba::rgb(88, 217, 234),
            Self::RunicCoreV2 => Rgba::rgb(95, 228, 247),
            Self::RunicShardV2 => Rgba::rgb(102, 239, 255),
            Self::RunicTotemV2 => Rgba::rgb(109, 220, 243),
            Self::RunicReliquaryV2 => Rgba::rgb(116, 231, 255),
            Self::RunicOrbV2 => Rgba::rgb(93, 242, 239),
            Self::RunicTalismanV2 => Rgba::rgb(100, 223, 252),
            Self::RunicBeaconV2 => Rgba::rgb(107, 234, 235),
            Self::RunicChaliceV2 => Rgba::rgb(114, 245, 248),
            Self::RunicMirrorV2 => Rgba::rgb(91, 226, 255),
            Self::RunicCompassV2 => Rgba::rgb(98, 237, 244),
            Self::RunicLanternV2 => Rgba::rgb(105, 218, 255),
            Self::RunicSealV2 => Rgba::rgb(112, 229, 240),
            Self::RunicIdolV2 => Rgba::rgb(89, 240, 253),
            Self::RunicMedallionV2 => Rgba::rgb(96, 221, 236),
            Self::PrimalSigilV2 => Rgba::rgb(59, 207, 113),
            Self::PrimalCoreV2 => Rgba::rgb(66, 218, 126),
            Self::PrimalShardV2 => Rgba::rgb(73, 229, 139),
            Self::PrimalTotemV2 => Rgba::rgb(80, 210, 122),
            Self::PrimalReliquaryV2 => Rgba::rgb(87, 221, 135),
            Self::PrimalOrbV2 => Rgba::rgb(64, 232, 118),
            Self::PrimalTalismanV2 => Rgba::rgb(71, 213, 131),
            Self::PrimalBeaconV2 => Rgba::rgb(78, 224, 114),
            Self::PrimalChaliceV2 => Rgba::rgb(85, 235, 127),
            Self::PrimalMirrorV2 => Rgba::rgb(62, 216, 140),
            Self::PrimalCompassV2 => Rgba::rgb(69, 227, 123),
            Self::PrimalLanternV2 => Rgba::rgb(76, 208, 136),
            Self::PrimalSealV2 => Rgba::rgb(83, 219, 119),
            Self::PrimalIdolV2 => Rgba::rgb(60, 230, 132),
            Self::PrimalMedallionV2 => Rgba::rgb(67, 211, 115),
            Self::ApexSigilV2 => Rgba::rgb(229, 48, 79),
            Self::ApexCoreV2 => Rgba::rgb(236, 59, 92),
            Self::ApexShardV2 => Rgba::rgb(243, 70, 105),
            Self::ApexTotemV2 => Rgba::rgb(250, 51, 88),
            Self::ApexReliquaryV2 => Rgba::rgb(255, 62, 101),
            Self::ApexOrbV2 => Rgba::rgb(234, 73, 84),
            Self::ApexTalismanV2 => Rgba::rgb(241, 54, 97),
            Self::ApexBeaconV2 => Rgba::rgb(248, 65, 80),
            Self::ApexChaliceV2 => Rgba::rgb(255, 76, 93),
            Self::ApexMirrorV2 => Rgba::rgb(232, 57, 106),
            Self::ApexCompassV2 => Rgba::rgb(239, 68, 89),
            Self::ApexLanternV2 => Rgba::rgb(246, 49, 102),
            Self::ApexSealV2 => Rgba::rgb(253, 60, 85),
            Self::ApexIdolV2 => Rgba::rgb(230, 71, 98),
            Self::ApexMedallionV2 => Rgba::rgb(237, 52, 81),
            Self::CrimsonSigilV2 => Rgba::rgb(224, 53, 53),
            Self::CrimsonCoreV2 => Rgba::rgb(231, 64, 66),
            Self::CrimsonShardV2 => Rgba::rgb(238, 75, 79),
            Self::CrimsonTotemV2 => Rgba::rgb(245, 56, 62),
            Self::CrimsonReliquaryV2 => Rgba::rgb(252, 67, 75),
            Self::CrimsonOrbV2 => Rgba::rgb(229, 78, 58),
            Self::CrimsonTalismanV2 => Rgba::rgb(236, 59, 71),
            Self::CrimsonBeaconV2 => Rgba::rgb(243, 70, 54),
            Self::CrimsonChaliceV2 => Rgba::rgb(250, 81, 67),
            Self::CrimsonMirrorV2 => Rgba::rgb(227, 62, 80),
            Self::CrimsonCompassV2 => Rgba::rgb(234, 73, 63),
            Self::CrimsonLanternV2 => Rgba::rgb(241, 54, 76),
            Self::CrimsonSealV2 => Rgba::rgb(248, 65, 59),
            Self::CrimsonIdolV2 => Rgba::rgb(225, 76, 72),
            Self::CrimsonMedallionV2 => Rgba::rgb(232, 57, 55),
            Self::LunarSigilV2 => Rgba::rgb(150, 165, 237),
            Self::LunarCoreV2 => Rgba::rgb(157, 176, 250),
            Self::LunarShardV2 => Rgba::rgb(164, 187, 255),
            Self::LunarTotemV2 => Rgba::rgb(171, 168, 246),
            Self::LunarReliquaryV2 => Rgba::rgb(178, 179, 255),
            Self::LunarOrbV2 => Rgba::rgb(155, 190, 242),
            Self::LunarTalismanV2 => Rgba::rgb(162, 171, 255),
            Self::LunarBeaconV2 => Rgba::rgb(169, 182, 238),
            Self::LunarChaliceV2 => Rgba::rgb(176, 193, 251),
            Self::LunarMirrorV2 => Rgba::rgb(153, 174, 255),
            Self::LunarCompassV2 => Rgba::rgb(160, 185, 247),
            Self::LunarLanternV2 => Rgba::rgb(167, 166, 255),
            Self::LunarSealV2 => Rgba::rgb(174, 177, 243),
            Self::LunarIdolV2 => Rgba::rgb(151, 188, 255),
            Self::LunarMedallionV2 => Rgba::rgb(158, 169, 239),
            Self::SpectralSigilV2 => Rgba::rgb(40, 197, 176),
            Self::SpectralCoreV2 => Rgba::rgb(40, 208, 189),
            Self::SpectralShardV2 => Rgba::rgb(44, 219, 202),
            Self::SpectralTotemV2 => Rgba::rgb(51, 200, 185),
            Self::SpectralReliquaryV2 => Rgba::rgb(58, 211, 198),
            Self::SpectralOrbV2 => Rgba::rgb(40, 222, 181),
            Self::SpectralTalismanV2 => Rgba::rgb(42, 203, 194),
            Self::SpectralBeaconV2 => Rgba::rgb(49, 214, 177),
            Self::SpectralChaliceV2 => Rgba::rgb(56, 225, 190),
            Self::SpectralMirrorV2 => Rgba::rgb(40, 206, 203),
            Self::SpectralCompassV2 => Rgba::rgb(40, 217, 186),
            Self::SpectralLanternV2 => Rgba::rgb(47, 198, 199),
            Self::SpectralSealV2 => Rgba::rgb(54, 209, 182),
            Self::SpectralIdolV2 => Rgba::rgb(40, 220, 195),
            Self::SpectralMedallionV2 => Rgba::rgb(40, 201, 178),
            Self::TitanSigilV2 => Rgba::rgb(202, 104, 40),
            Self::TitanCoreV2 => Rgba::rgb(209, 115, 40),
            Self::TitanShardV2 => Rgba::rgb(216, 126, 40),
            Self::TitanTotemV2 => Rgba::rgb(223, 107, 40),
            Self::TitanReliquaryV2 => Rgba::rgb(230, 118, 40),
            Self::TitanOrbV2 => Rgba::rgb(207, 129, 40),
            Self::TitanTalismanV2 => Rgba::rgb(214, 110, 40),
            Self::TitanBeaconV2 => Rgba::rgb(221, 121, 40),
            Self::TitanChaliceV2 => Rgba::rgb(228, 132, 40),
            Self::TitanMirrorV2 => Rgba::rgb(205, 113, 40),
            Self::TitanCompassV2 => Rgba::rgb(212, 124, 40),
            Self::TitanLanternV2 => Rgba::rgb(219, 105, 40),
            Self::TitanSealV2 => Rgba::rgb(226, 116, 40),
            Self::TitanIdolV2 => Rgba::rgb(203, 127, 40),
            Self::TitanMedallionV2 => Rgba::rgb(210, 108, 40),
            Self::NexusSigilV2 => Rgba::rgb(153, 70, 232),
            Self::NexusCoreV2 => Rgba::rgb(160, 81, 245),
            Self::NexusShardV2 => Rgba::rgb(167, 92, 255),
            Self::NexusTotemV2 => Rgba::rgb(174, 73, 241),
            Self::NexusReliquaryV2 => Rgba::rgb(181, 84, 254),
            Self::NexusOrbV2 => Rgba::rgb(158, 95, 237),
            Self::NexusTalismanV2 => Rgba::rgb(165, 76, 250),
            Self::NexusBeaconV2 => Rgba::rgb(172, 87, 233),
            Self::NexusChaliceV2 => Rgba::rgb(179, 98, 246),
            Self::NexusMirrorV2 => Rgba::rgb(156, 79, 255),
            Self::NexusCompassV2 => Rgba::rgb(163, 90, 242),
            Self::NexusLanternV2 => Rgba::rgb(170, 71, 255),
            Self::NexusSealV2 => Rgba::rgb(177, 82, 238),
            Self::NexusIdolV2 => Rgba::rgb(154, 93, 251),
            Self::NexusMedallionV2 => Rgba::rgb(161, 74, 234),
        }
    }
    /// Apply a relic after character, meta, passive and synergy bonuses.
    pub fn apply(self, stats: &mut Stats) {
        match self {
            Self::EmberCore => {
                stats.might += 0.14;
                stats.max_hp *= 0.92;
            }
            Self::BastionSigil => {
                stats.armor += 2.0;
                stats.move_speed *= 0.90;
            }
            Self::ChronoGear => {
                stats.cooldown = (stats.cooldown - 0.09).max(0.42);
                stats.greed *= 0.90;
            }
            Self::BloodChalice => {
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::HuntersLens => {
                stats.crit_chance += 0.08;
                stats.magnet *= 0.85;
            }
            Self::WindFeather => {
                stats.move_speed += 28.0;
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::FortuneDie => {
                stats.luck += 0.18;
                stats.might = (stats.might - 0.06).max(0.5);
            }
            Self::CollectorsBell => {
                stats.magnet += 0.35;
                stats.greed += 0.10;
                stats.cooldown += 0.06;
            }
            Self::TitanHeart => {
                stats.max_hp += 28.0;
                stats.move_speed = (stats.move_speed - 12.0).max(80.0);
            }
            Self::VoidPrism => {
                stats.area += 0.18;
                stats.cooldown += 0.08;
            }
            Self::GoldScarab => {
                stats.greed += 0.28;
                stats.might = (stats.might - 0.08).max(0.5);
            }
            Self::EchoCrown => {
                stats.might += 0.05;
                stats.crit_chance += 0.05;
                stats.luck += 0.08;
            }
            Self::LeviathanScale => {
                stats.max_hp += 24.0;
                stats.armor += 1.0;
                stats.move_speed *= 0.92;
            }
            Self::PhoenixAsh => {
                stats.regen += 1.0;
                stats.might += 0.12;
                stats.max_hp = (stats.max_hp - 12.0).max(30.0);
            }
            Self::RiftCompass => {
                stats.area += 0.16;
                stats.magnet += 0.12;
                stats.cooldown += 0.06;
            }
            Self::BloodMoonIdol => {
                stats.crit_chance += 0.12;
                stats.move_speed += 14.0;
                stats.greed *= 0.90;
            }
            Self::PrismaticShard => {
                stats.area += 0.10;
                stats.crit_chance += 0.06;
                stats.greed *= 0.94;
            }
            Self::StormCapacitor => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.move_speed += 14.0;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ChronoPendulum => {
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
                stats.luck += 0.08;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::SolarAegis => {
                stats.armor += 1.5;
                stats.regen += 0.5;
                stats.max_hp += 12.0;
                stats.move_speed = (stats.move_speed - 8.0).max(80.0);
            }
            Self::VoidHeart => {
                stats.area += 0.16;
                stats.might += 0.10;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::ThunderEmblem => {
                stats.crit_chance = (stats.crit_chance + 0.10).min(0.75);
                stats.cooldown = (stats.cooldown - 0.05).max(0.42);
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::FrostCrystal => {
                stats.armor += 1.2;
                stats.area += 0.12;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ObsidianShard => {
                stats.might += 0.15;
                stats.armor += 0.8;
                stats.luck = (stats.luck - 0.08).max(0.0);
            }
            Self::AetherLens => {
                stats.area += 0.12;
                stats.crit_chance = (stats.crit_chance + 0.06).min(0.75);
                stats.greed *= 0.94;
            }
            Self::CrimsonFang => {
                stats.might += 0.14;
                stats.regen += 0.4;
                stats.max_hp = (stats.max_hp - 12.0).max(30.0);
            }
            Self::RunicPlate => {
                stats.armor += 2.0;
                stats.max_hp += 16.0;
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
            Self::GaleBoots => {
                stats.move_speed += 24.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::StarlightOrb => {
                stats.luck += 0.14;
                stats.area += 0.10;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::VenomVial => {
                stats.crit_chance = (stats.crit_chance + 0.10).min(0.75);
                stats.might += 0.08;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::AstralCompass => {
                stats.magnet += 0.25;
                stats.luck += 0.12;
                stats.cooldown += 0.05;
            }
            Self::IronHeart => {
                stats.max_hp += 32.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 12.0).max(80.0);
            }
            Self::SunfireCore => {
                stats.might += 0.16;
                stats.area += 0.10;
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::ShadowCloak => {
                stats.move_speed += 18.0;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ArcaneTome => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.luck += 0.12;
                stats.greed *= 0.92;
            }
            Self::TitanCrest => {
                stats.max_hp += 20.0;
                stats.armor += 1.0;
                stats.might += 0.06;
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
            Self::DawnPrism => {
                stats.might += 0.10;
                stats.luck += 0.10;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::DuskSigil => {
                stats.armor += 1.5;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
            Self::MagmaHeart => {
                stats.might += 0.16;
                stats.regen += 0.5;
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::GlacierShard => {
                stats.armor += 2.0;
                stats.area += 0.14;
                stats.move_speed = (stats.move_speed - 12.0).max(80.0);
            }
            Self::TempestBell => {
                stats.cooldown = (stats.cooldown - 0.07).max(0.42);
                stats.move_speed += 18.0;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::VoidKey => {
                stats.area += 0.18;
                stats.luck += 0.10;
                stats.cooldown += 0.05;
            }
            Self::GoldenIdol => {
                stats.greed += 0.24;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.08).max(0.5);
            }
            Self::BloodRuby => {
                stats.crit_chance = (stats.crit_chance + 0.12).min(0.75);
                stats.might += 0.12;
                stats.max_hp = (stats.max_hp - 14.0).max(30.0);
            }
            Self::EmeraldLeaf => {
                stats.regen += 0.9;
                stats.magnet += 0.20;
                stats.might = (stats.might - 0.06).max(0.5);
            }
            Self::SapphireEye => {
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
                stats.area += 0.12;
                stats.greed *= 0.92;
            }
            Self::IronBuckler => {
                stats.armor += 2.2;
                stats.max_hp += 18.0;
                stats.move_speed = (stats.move_speed - 14.0).max(80.0);
            }
            Self::ZephyrPlume => {
                stats.move_speed += 28.0;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::ChronoHourglass => {
                stats.cooldown = (stats.cooldown - 0.09).max(0.42);
                stats.luck += 0.10;
                stats.might = (stats.might - 0.08).max(0.5);
            }
            Self::SolarCrown => {
                stats.might += 0.14;
                stats.greed += 0.14;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::AbyssalPearl => {
                stats.area += 0.16;
                stats.crit_chance = (stats.crit_chance + 0.10).min(0.75);
                stats.greed *= 0.90;
            }
            Self::RunicStone => {
                stats.armor += 1.8;
                stats.regen += 0.6;
                stats.move_speed = (stats.move_speed - 8.0).max(80.0);
            }
            Self::SparkCoil => {
                stats.cooldown = (stats.cooldown - 0.07).max(0.42);
                stats.move_speed += 14.0;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::VenomFang => {
                stats.might += 0.14;
                stats.crit_chance = (stats.crit_chance + 0.08).min(0.75);
                stats.max_hp = (stats.max_hp - 12.0).max(30.0);
            }
            Self::MagnetCore => {
                stats.magnet += 0.40;
                stats.greed += 0.12;
                stats.cooldown += 0.04;
            }
            Self::StarlightShard => {
                stats.luck += 0.14;
                stats.crit_chance = (stats.crit_chance + 0.12).min(0.75);
                stats.greed *= 0.90;
            }
            Self::TitanSigil => {
                stats.max_hp += 36.0;
                stats.armor += 1.5;
                stats.move_speed = (stats.move_speed - 14.0).max(80.0);
            }
            Self::PhoenixFeather => {
                stats.regen += 1.1;
                stats.might += 0.10;
                stats.max_hp = (stats.max_hp - 12.0).max(30.0);
            }
            Self::ShadowOrb => {
                stats.move_speed += 16.0;
                stats.crit_chance = (stats.crit_chance + 0.12).min(0.75);
                stats.armor = (stats.armor - 1.0).max(0.0);
            }
            Self::ArcaneChalice => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.regen += 0.6;
                stats.might = (stats.might - 0.08).max(0.5);
            }
            Self::ObsidianRing => {
                stats.might += 0.15;
                stats.armor += 1.0;
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
            Self::FrostSigil => {
                stats.area += 0.16;
                stats.armor += 1.5;
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
            Self::ThunderCore => {
                stats.cooldown = (stats.cooldown - 0.08).max(0.42);
                stats.might += 0.12;
                stats.max_hp = (stats.max_hp - 12.0).max(30.0);
            }
            Self::AetherCrown => {
                stats.area += 0.14;
                stats.luck += 0.14;
                stats.might = (stats.might - 0.08).max(0.5);
            }
            Self::SolarScarab => {
                stats.greed += 0.26;
                stats.might += 0.10;
                stats.max_hp = (stats.max_hp - 10.0).max(30.0);
            }
            Self::AstralHeart => {
                stats.max_hp += 28.0;
                stats.cooldown = (stats.cooldown - 0.06).max(0.42);
                stats.move_speed = (stats.move_speed - 10.0).max(80.0);
            }
            Self::SolarisSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::SolarisCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::SolarisShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::SolarisTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::SolarisReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::SolarisOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::SolarisTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::SolarisBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::SolarisChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::SolarisMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::SolarisCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::SolarisLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::SolarisSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::SolarisIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::SolarisMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::VoidbornSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::VoidbornCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::VoidbornShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::VoidbornTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::VoidbornReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::VoidbornOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::VoidbornTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::VoidbornBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::VoidbornChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::VoidbornMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::VoidbornCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::VoidbornLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::VoidbornSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::VoidbornIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::VoidbornMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ChronoSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::ChronoCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ChronoShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::ChronoTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::ChronoReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ChronoOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::ChronoTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ChronoBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::ChronoChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::ChronoMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ChronoCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::ChronoLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ChronoSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::ChronoIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::ChronoMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::StormSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::StormCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::StormShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::StormTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::StormReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::StormOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::StormTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::StormBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::StormChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::StormMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::StormCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::StormLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::StormSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::StormIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::StormMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::FrostSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::FrostCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::FrostShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::FrostTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::FrostReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::FrostOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::FrostTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::FrostBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::FrostChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::FrostMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::FrostCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::FrostLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::FrostSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::FrostIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::FrostMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::EmberSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::EmberCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::EmberShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::EmberTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::EmberReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::EmberOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::EmberTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::EmberBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::EmberChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::EmberMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::EmberCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::EmberLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::EmberSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::EmberIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::EmberMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::VerdantSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::VerdantCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::VerdantShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::VerdantTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::VerdantReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::VerdantOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::VerdantTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::VerdantBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::VerdantChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::VerdantMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::VerdantCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::VerdantLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::VerdantSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::VerdantIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::VerdantMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ObsidianSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::ObsidianCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ObsidianShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::ObsidianTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::ObsidianReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ObsidianOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::ObsidianTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ObsidianBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::ObsidianChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::ObsidianMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ObsidianCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::ObsidianLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ObsidianSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::ObsidianIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::ObsidianMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::AstralSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::AstralCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::AstralShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::AstralTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::AstralReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::AstralOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::AstralTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::AstralBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::AstralChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::AstralMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::AstralCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::AstralLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::AstralSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::AstralIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::AstralMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::AetherSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::AetherCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::AetherShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::AetherTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::AetherReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::AetherOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::AetherTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::AetherBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::AetherChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::AetherMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::AetherCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::AetherLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::AetherSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::AetherIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::AetherMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::AbyssalSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::AbyssalCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::AbyssalShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::AbyssalTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::AbyssalReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::AbyssalOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::AbyssalTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::AbyssalBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::AbyssalChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::AbyssalMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::AbyssalCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::AbyssalLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::AbyssalSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::AbyssalIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::AbyssalMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::RadiantSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::RadiantCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::RadiantShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::RadiantTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::RadiantReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::RadiantOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::RadiantTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::RadiantBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::RadiantChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::RadiantMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::RadiantCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::RadiantLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::RadiantSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::RadiantIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::RadiantMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::RunicSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::RunicCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::RunicShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::RunicTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::RunicReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::RunicOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::RunicTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::RunicBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::RunicChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::RunicMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::RunicCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::RunicLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::RunicSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::RunicIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::RunicMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::PrimalSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::PrimalCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::PrimalShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::PrimalTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::PrimalReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::PrimalOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::PrimalTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::PrimalBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::PrimalChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::PrimalMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::PrimalCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::PrimalLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::PrimalSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::PrimalIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::PrimalMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ApexSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::ApexCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ApexShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::ApexTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::ApexReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ApexOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::ApexTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ApexBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::ApexChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::ApexMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::ApexCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::ApexLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::ApexSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::ApexIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::ApexMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::CrimsonSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::CrimsonCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::CrimsonShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::CrimsonTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::CrimsonReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::CrimsonOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::CrimsonTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::CrimsonBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::CrimsonChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::CrimsonMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::CrimsonCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::CrimsonLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::CrimsonSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::CrimsonIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::CrimsonMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::LunarSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::LunarCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::LunarShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::LunarTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::LunarReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::LunarOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::LunarTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::LunarBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::LunarChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::LunarMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::LunarCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::LunarLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::LunarSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::LunarIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::LunarMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::SpectralSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::SpectralCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::SpectralShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::SpectralTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::SpectralReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::SpectralOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::SpectralTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::SpectralBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::SpectralChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::SpectralMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::SpectralCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::SpectralLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::SpectralSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::SpectralIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::SpectralMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::TitanSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::TitanCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::TitanShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::TitanTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::TitanReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::TitanOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::TitanTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::TitanBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::TitanChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::TitanMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::TitanCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::TitanLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::TitanSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::TitanIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::TitanMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::NexusSigilV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::NexusCoreV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::NexusShardV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::NexusTotemV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::NexusReliquaryV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::NexusOrbV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::NexusTalismanV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::NexusBeaconV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::NexusChaliceV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::NexusMirrorV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
            Self::NexusCompassV2 => {
                stats.might += 0.10;
                stats.crit_chance = (stats.crit_chance + 0.05).min(0.75);
                stats.max_hp = (stats.max_hp - 6.0).max(30.0);
            }
            Self::NexusLanternV2 => {
                stats.max_hp += 18.0;
                stats.armor += 1.2;
                stats.move_speed = (stats.move_speed - 6.0).max(80.0);
            }
            Self::NexusSealV2 => {
                stats.move_speed += 18.0;
                stats.cooldown = (stats.cooldown - 0.04).max(0.42);
                stats.regen = (stats.regen - 0.4).max(0.0);
            }
            Self::NexusIdolV2 => {
                stats.area += 0.12;
                stats.luck += 0.12;
                stats.might = (stats.might - 0.05).max(0.5);
            }
            Self::NexusMedallionV2 => {
                stats.greed += 0.18;
                stats.regen += 0.8;
                stats.max_hp = (stats.max_hp - 8.0).max(30.0);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relic_catalog_has_sixteen_unique_choices() {
        for (index, relic) in RelicKind::ALL.iter().enumerate() {
            assert!(!RelicKind::ALL[index + 1..].contains(relic));
        }
        assert_eq!(RelicKind::ALL.len(), 366);
    }
    #[test]
    fn relics_have_names_and_descriptions() {
        for relic in RelicKind::ALL {
            assert!(!relic.name().is_empty());
            assert!(!relic.description().is_empty());
        }
    }
    #[test]
    fn offensive_relic_has_a_real_tradeoff() {
        let mut stats = Stats::default();
        RelicKind::EmberCore.apply(&mut stats);
        assert!(stats.might > 1.0);
        assert!(stats.max_hp < 100.0);
    }
    #[test]
    fn defensive_relic_changes_survivability() {
        let mut stats = Stats::default();
        RelicKind::BastionSigil.apply(&mut stats);
        assert_eq!(stats.armor, 2.0);
        assert!(stats.move_speed < 230.0);
    }
}

#[cfg(test)]
mod ascension_tests {
    use super::*;

    #[test]
    fn new_relics_apply_distinct_tradeoffs() {
        let base = Stats::default();
        let mut leviathan = base.clone();
        RelicKind::LeviathanScale.apply(&mut leviathan);
        assert!(leviathan.max_hp > base.max_hp && leviathan.armor > base.armor);
        assert!(leviathan.move_speed < base.move_speed);

        let mut phoenix = base.clone();
        RelicKind::PhoenixAsh.apply(&mut phoenix);
        assert!(phoenix.regen > base.regen && phoenix.might > base.might);
        assert!(phoenix.max_hp < base.max_hp);

        let mut compass = base.clone();
        RelicKind::RiftCompass.apply(&mut compass);
        assert!(compass.area > base.area && compass.magnet > base.magnet);
        assert!(compass.cooldown > base.cooldown);

        let mut idol = base.clone();
        RelicKind::BloodMoonIdol.apply(&mut idol);
        assert!(idol.crit_chance > base.crit_chance && idol.move_speed > base.move_speed);
        assert!(idol.greed < base.greed);
    }
}
