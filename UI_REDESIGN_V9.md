# UI REDESIGN V9 — Runtime component system

Target branch: v9.0.0-work
Visual language: dark enamel, bevelled metal, engraved separators, controlled accent light and readable Russian labels.

## Implemented shared components

- panel(): layered shadow, enamel face, inset bevels, edge highlight, corner rivets and accent rail.
- draw_action_button(): idle/hover contrast, bevel, shadow, metal edge, highlight line and accent glow; existing hitboxes and input handling are retained.
- draw_ui_frame_v9(): common menu frame, corner marks, header rule and small navigation/version labels, applied by the UI screen dispatcher.
- draw_gear_preview(): 40 catalog-specific icon constructions; no ten-icon modulo palette repeated over the catalog.
- draw_hero_icon(): portrait icon delegates to draw_hero_model_v9, so class identity is shared with the in-run model.

The established screens remain wired to the same gameplay/navigation flow: Main Menu, Title/Hero Select, Meta Shop, Loadout and Profile/Codex. Combat UI, Level-up, Intermission Shop, Pause and Results continue using their existing screen/state flow and share the updated drawing primitives where those components are called.

## Loadout and icon catalogue

The 40 icons map directly to GearKind::index():

WarDrum, AegisCoil, PhaseBoots, PrismLens, ChronoSpindle, GreedEngine, CrystalCore, StormHarness, TemporalOrb, BastionPlate, VoidRing, ThunderGauntlet, FrostMantle, ObsidianGreaves, AetherCrown, CrimsonCloak, RunicShield, GaleGreaves, StarlightPendant, VenomBracers, AstralAstrolabe, IronPauldrons, SunfireBelt, ShadowHood, ArcaneCodex, TitanGauntlets, DawnBlade, GlacierHelm, TempestBoots, VoidAmulet, GoldenCrown, EmeraldCloak, SolarPauldrons, AbyssalHelm, MagnetGloves, StarlightMantle, ArcaneOrb, FrostAmulet, ThunderBelt and AstralCrown.

All UI copy remains Russian. No new font file or external image dependency is introduced.

## Scope and limits

This pass unifies the component language and adds the 40-item icon catalogue. It does not claim a full re-layout of every one of the 18+ logical screens, custom typography assets, new keyboard-focus state model, tooltip replacement, or a full DPI/accessibility audit. The original screen geometry, navigation and hit-test behaviour are retained; runtime visual review remains necessary.
