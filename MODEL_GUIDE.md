# MODEL GUIDE V9 — Procedural model implementation

Target branch: v9.0.0-work
Baseline: fc1294a03a6d7a0a9f2ac6c33fac7120b158416c
Renderer: src/main.rs (macroquad); presentation metadata: src/visual.rs (std-only).

## Architecture and invariants

The game uses an immediate-mode macroquad renderer. Models are composed from deterministic vector geometry: ellipses, segments, faceted plates, highlights, seams and local glows. There is no new runtime asset dependency, GPU skeletal animation system or external sprite atlas. The original hero/gameplay enums and gameplay state remain authoritative; renderer branches consume those enums without changing their meaning.

src/characters.rs, src/game.rs, save codecs, RNG, balance tables and the fixed-step simulation are outside this visual pass. Macroquad calls remain in src/main.rs; src/visual.rs contains std-only motion/profile data.

## Seven hero rigs and clips

draw_hero_model_v9 has seven distinct geometry branches:

| Character | Silhouette / construction |
|---|---|
| Ranger | slim torso, long legs, hood rim and quiver strap |
| Juggernaut | broad shoulders, heavy forearms, low mass distribution and plated chest |
| Oracle | floating robe, suspended core and paired focus relics |
| Arcanist | tall mantle, offset staff and orbiting arcane nodes |
| Vanguard | stable armoured body and large independent shield |
| Engineer | compact tool pack, utility core and modular arm/leg silhouette |
| Chronomancer | split trailing mantle and two offset time rings |

The same model function is used for in-run hero rendering and portrait cards. HeroAction includes Idle, Run, Dash, Attack, Hurt, Death and Victory. hero_animation provides character-specific cadence and bounded presentation envelopes. These are procedural poses and shape transforms; they are not seven authored skeletal armatures with 8–12 stored keyframes per clip.

## Eleven enemy models

draw_enemy_model is the authoritative base renderer, with separate body plans for:

1. Chaser — segmented insectoid with four articulated legs and antennae.
2. Runner — long-legged sprinter, narrow ribcage and balancing tail.
3. Tank — broad beetle shell, layered plates and tusks.
4. Elite — upright asymmetrical champion with an oversized gauntlet.
5. Boss base — armoured humanoid foundation before the archetype-specific model.
6. EmberHound — quadruped furnace hound with muzzle and ember tail.
7. BriarGuard — braided root trunk, branches and thorn crown.
8. FrostWisp — floating faceted core with trailing veils and shards.
9. RiftStalker — narrow hood, long limbs and split cloak.
10. ArchiveSentinel — floating reliquary with stacked plates and orbiting glyphs.
11. CrimsonDuelist — slim fighter with two blade arms and articulated legs.

The previous separate anatomy overlay and primitive arrow/triangle base path have been removed.

## Thirty boss models and phase language

draw_boss_anatomy_v9 matches all 30 BossArchetype::index() values individually: Warden, Ravager, Artillerist, Broodmother, Stormcaller, Devourer, Harbinger, Eclipse Monarch, Abyssal Twin, Crystal Weaver, Tempest Archon, Obsidian Titan, Astral Weaver, Solar Seraph, Abyssal Leviathan, Aether Archmage, Marsh Hydra, Runic Golem, Starlight Wisp, Shadow Stalker, Venom Queen, Iron Colossus, Frost Monarch, Thunder Drake, Nexus Overlord, Dawn Herald, Dusk Reaper, Magma Behemoth, Glacier Warden and Tempest Empress.

The model construction changes its plates, appendages, core visibility and energy attachments at phases 2 and 3. draw_boss_telegraph_v9 has a matching 30-way archetype dispatch for shield fan, cleaver arc, artillery reticle, brood cluster, forked lightning, sinkhole, cross-sweep, eclipse crescent, twin zones, crystal spokes, cyclone, seismic plates, astral web, sunburst, leviathan path, mage glyph, hydra strikes, rune grid, star cluster, shadow slit, poison pools, industrial crosshair, frost ring, thunder lanes, nexus portal, dawn spokes, scythe sweep, magma fractures, glacier shards and tempest crown.

## Weapons and fusion VFX

The held weapon render retains the eight existing WeaponKind forms. draw_weapon_discharge_v9 adds individual signatures for Pistol, Shotgun, Orbit, Aura, Knife, Lightning, Boomerang and Mine. draw_fusion_signature_v9 dispatches over fusion indices 0–27; each index has a different line/ring/arc/impact composition. The quality setting reduces decorative detail but leaves the primary signature visible.

## Biome renderer

draw_run_backdrop includes 24 indexed distant scenes (forges, ramparts, archive colonnades, void gates, crystal skyline, storm towers, pylons and other distinct horizon structures). draw_arena selects surface engraving/floor motifs. draw_weather dispatches all 24 biome indices to different ambient particle motifs. The scene structures remain in the far background; the central combat field remains clear. Side landmark-tree props and abstract side blobs are not part of this design.

## LOD and runtime assets

Quality budgets cap background stars/weather and secondary VFX. Current geometry is procedural and is not atlas-batched; no claim of a dedicated mesh-batching/culling pipeline is made here. The CC0 reference atlas in assets/v9/production-atlas.svg is generated by tools/generate_v9_assets.py; it documents silhouette families and is not loaded by runtime.

## Remaining distinction from a sprite/rig production pipeline

This delivery provides independent authored procedural silhouettes and per-class animation envelopes, not separately skinned skeletons, hand-keyed clip libraries, or 2D sprite sheets integrated into runtime. Runtime visuals and source geometry should be reviewed in the owner's build before final release acceptance.
