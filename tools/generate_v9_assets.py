#!/usr/bin/env python3
"""Deterministic, stdlib-only SVG reference atlas generator for Arena Survivor V9.

Run: python3 tools/generate_v9_assets.py
Outputs: assets/v9/production-atlas.svg and assets/v9/manifest.json

The runtime renderer is procedural in src/main.rs. This atlas is a source/reference
sheet for artists and reviewers; it is not loaded by the game at runtime.
"""
from __future__ import annotations

import html
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "v9"
CELL_W = 128
CELL_H = 132
COLS = 8

CATALOG = {
    "heroes": [
        "Ranger", "Juggernaut", "Oracle", "Arcanist",
        "Vanguard", "Engineer", "Chronomancer",
    ],
    "enemies": [
        "Chaser", "Runner", "Tank", "Elite", "Boss",
        "EmberHound", "BriarGuard", "FrostWisp",
        "RiftStalker", "ArchiveSentinel", "CrimsonDuelist",
    ],
    "bosses": [
        "Warden", "Ravager", "Artillerist", "Broodmother", "Stormcaller",
        "Devourer", "Harbinger", "EclipseMonarch", "AbyssalTwin",
        "CrystalWeaver", "TempestArchon", "ObsidianTitan", "AstralWeaver",
        "SolarSeraph", "AbyssalLeviathan", "AetherArchmage", "MarshHydra",
        "RunicGolem", "StarlightWisp", "ShadowStalker", "VenomQueen",
        "IronColossus", "FrostMonarch", "ThunderDrake", "NexusOverlord",
        "DawnHerald", "DuskReaper", "MagmaBehemoth", "GlacierWarden",
        "TempestEmpress",
    ],
    "biomes": [
        "AshenFoundry", "VerdantRift", "FrozenSanctum", "VoidCore",
        "SunkenArchive", "CrimsonCitadel", "CrystalAbyss", "StormSpire",
        "ObsidianForge", "AstralVault", "SolarBastion", "AbyssalRift",
        "AetherSpire", "CrimsonMarsh", "RunicSanctuary", "StarlightGlade",
        "ShadowCatacomb", "VenomHollow", "IronCitadel", "FrostPeak",
        "ThunderPlateau", "AstralNexus", "DawnCitadel", "DuskHollow",
    ],
    "gear": [
        "WarDrum", "AegisCoil", "PhaseBoots", "PrismLens", "ChronoSpindle",
        "GreedEngine", "CrystalCore", "StormHarness", "TemporalOrb",
        "BastionPlate", "VoidRing", "ThunderGauntlet", "FrostMantle",
        "ObsidianGreaves", "AetherCrown", "CrimsonCloak", "RunicShield",
        "GaleGreaves", "StarlightPendant", "VenomBracers", "AstralAstrolabe",
        "IronPauldrons", "SunfireBelt", "ShadowHood", "ArcaneCodex",
        "TitanGauntlets", "DawnBlade", "GlacierHelm", "TempestBoots",
        "VoidAmulet", "GoldenCrown", "EmeraldCloak", "SolarPauldrons",
        "AbyssalHelm", "MagnetGloves", "StarlightMantle", "ArcaneOrb",
        "FrostAmulet", "ThunderBelt", "AstralCrown",
    ],
    "weapons": [
        "Pistol", "Shotgun", "Orbit", "Aura",
        "Knife", "Lightning", "Boomerang", "Mine",
    ],
    "fusions": [f"Fusion{i + 1:02d}" for i in range(28)],
}

PALETTE = [
    "#ed985d", "#55c99d", "#78c5ef", "#ad8be7",
    "#e9c16f", "#e36c76", "#6dd8d0", "#ced9e4",
]


def hue(index: int, category: int) -> str:
    return PALETTE[(index * 3 + category * 5) % len(PALETTE)]


def tile(name: str, index: int, category: int, x: int, y: int) -> str:
    accent = hue(index, category)
    dark = "#152438"
    bright = "#f0eee6"
    cx = x + CELL_W // 2
    cy = y + 52
    r = 22 + (index % 5) * 2
    rot = (index * 17 + category * 13) % 360
    bits = [
        f'<g transform="translate({cx} {cy})">',
        f'<ellipse cx="0" cy="27" rx="{r * 0.88:.1f}" ry="5" fill="#050a12" opacity=".58"/>',
    ]
    mode = (index + category * 2) % 8
    if mode == 0:
        bits += [
            f'<path d="M {-r} -8 Q {-r*0.8} {-r*1.35} 0 {-r*1.1} Q {r*0.8} {-r*1.35} {r} -8 L {r*0.55} {r} L {-r*0.55} {r} Z" fill="{accent}" stroke="{bright}" stroke-opacity=".72" stroke-width="2"/>',
            f'<ellipse cx="0" cy="-{r*0.45:.1f}" rx="{r*0.28:.1f}" ry="{r*0.24:.1f}" fill="{dark}"/>',
        ]
    elif mode == 1:
        bits += [
            f'<path d="M 0 {-r*1.35:.1f} L {r*0.76:.1f} {-r*0.35:.1f} L {r*0.62:.1f} {r*0.78:.1f} L 0 {r*1.3:.1f} L {-r*0.62:.1f} {r*0.78:.1f} L {-r*0.76:.1f} {-r*0.35:.1f} Z" fill="{accent}" stroke="{bright}" stroke-width="2"/>',
            f'<path d="M 0 {-r:.1f} L 0 {r*0.95:.1f}" stroke="{dark}" stroke-width="4"/>',
        ]
    elif mode == 2:
        bits += [
            f'<ellipse rx="{r*0.9:.1f}" ry="{r*0.58:.1f}" fill="{accent}" stroke="{bright}" stroke-width="2"/>',
            f'<ellipse rx="{r*0.52:.1f}" ry="{r*0.30:.1f}" fill="{dark}"/>',
            f'<ellipse rx="{r*0.20:.1f}" ry="{r*0.12:.1f}" fill="{bright}"/>',
        ]
    elif mode == 3:
        for side in (-1, 1):
            bits += [
                f'<path d="M {side*r*0.22:.1f} {-r*0.4:.1f} Q {side*r*1.2:.1f} {-r*0.9:.1f} {side*r*1.15:.1f} {r*0.7:.1f}" fill="none" stroke="{accent}" stroke-width="{r*0.18:.1f}" stroke-linecap="round"/>',
                f'<circle cx="{side*r*1.08:.1f}" cy="{r*0.72:.1f}" r="{r*0.13:.1f}" fill="{bright}"/>',
            ]
        bits.append(f'<circle r="{r*0.42:.1f}" fill="{dark}" stroke="{accent}" stroke-width="4"/>')
    elif mode == 4:
        bits += [
            f'<path d="M {-r*0.92:.1f} {-r*0.45:.1f} L {r*0.82:.1f} {-r*0.45:.1f} L {r*0.65:.1f} {r*0.72:.1f} L {-r*0.68:.1f} {r*0.72:.1f} Z" fill="{dark}" stroke="{accent}" stroke-width="4"/>',
            f'<path d="M {-r*0.66:.1f} 0 L {r*0.64:.1f} 0 M 0 {-r*0.44:.1f} L 0 {r*0.70:.1f}" stroke="{bright}" stroke-width="3"/>',
        ]
    elif mode == 5:
        bits += [
            f'<circle r="{r*0.9:.1f}" fill="none" stroke="{accent}" stroke-width="5"/>',
            f'<circle r="{r*0.58:.1f}" fill="none" stroke="{bright}" stroke-width="2"/>',
            f'<path d="M {-r:.1f} 0 L {r:.1f} 0 M 0 {-r:.1f} L 0 {r:.1f}" stroke="{accent}" stroke-width="2"/>',
        ]
    elif mode == 6:
        bits += [
            f'<path d="M {-r*0.82:.1f} {-r*0.6:.1f} L {-r*0.18:.1f} {-r*1.1:.1f} L {r*0.22:.1f} {-r*0.45:.1f} L {r*0.86:.1f} {-r*0.05:.1f} L {r*0.38:.1f} {r*0.86:.1f} L {-r*0.52:.1f} {r*0.86:.1f} Z" fill="{accent}" stroke="{bright}" stroke-width="2"/>',
            f'<path d="M {-r*0.4:.1f} 0 L {r*0.4:.1f} 0" stroke="{dark}" stroke-width="4"/>',
        ]
    else:
        bits += [
            f'<path d="M {-r*0.88:.1f} {-r*0.5:.1f} Q 0 {-r*1.45:.1f} {r*0.88:.1f} {-r*0.5:.1f} L {r*0.65:.1f} {r*0.7:.1f} Q 0 {r*1.0:.1f} {-r*0.65:.1f} {r*0.7:.1f} Z" fill="{accent}" stroke="{bright}" stroke-width="2"/>',
            f'<path d="M {-r*0.5:.1f} {-r*0.1:.1f} Q 0 {r*0.30:.1f} {r*0.5:.1f} {-r*0.1:.1f}" fill="none" stroke="{dark}" stroke-width="3"/>',
        ]
    for detail in range(3):
        a = math.radians(rot + detail * 120)
        dx, dy = math.cos(a) * (r + 9), math.sin(a) * (r + 9)
        bits.append(f'<circle cx="{dx:.1f}" cy="{dy:.1f}" r="2.6" fill="{bright}" opacity=".72"/>')
    bits.append("</g>")
    label = html.escape(name)
    bits.append(
        f'<text x="{cx}" y="{y + 112}" text-anchor="middle" '
        f'font-family="sans-serif" font-size="10" fill="#dbe5ed">{label}</text>'
    )
    return "\n".join(bits)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    records = []
    flat = []
    category_order = list(CATALOG)
    for cat_index, (category, names) in enumerate(CATALOG.items()):
        for local_index, name in enumerate(names):
            flat.append((category, cat_index, local_index, name))
            records.append({
                "category": category,
                "index": local_index,
                "name": name,
                "source": "tools/generate_v9_assets.py",
                "license": "CC0-1.0",
                "runtime_loaded": False,
            })
    rows = (len(flat) + COLS - 1) // COLS
    width, height = COLS * CELL_W, rows * CELL_H
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
        '<title>Arena Survivor V9 procedural model and VFX reference atlas</title>',
        '<desc>Original deterministic vector reference glyphs. Runtime rendering remains procedural in src/main.rs.</desc>',
        '<rect width="100%" height="100%" fill="#07101c"/>',
    ]
    for flat_index, (category, cat_index, local_index, name) in enumerate(flat):
        col, row = flat_index % COLS, flat_index // COLS
        x, y = col * CELL_W, row * CELL_H
        svg.append(
            f'<g data-category="{category}" data-index="{local_index}" transform="translate(0 0)">'
            f'<rect x="{x + 4}" y="{y + 4}" width="{CELL_W - 8}" height="{CELL_H - 8}" '
            'rx="10" fill="#0d1a2a" stroke="#30455b" stroke-width="1"/>'
            + tile(name, local_index, cat_index, x, y)
            + '</g>'
        )
    svg.append("</svg>")
    (OUT / "production-atlas.svg").write_text("\n".join(svg), encoding="utf-8")
    manifest = {
        "title": "Arena Survivor V9 procedural reference atlas",
        "license": "CC0-1.0",
        "generator": "tools/generate_v9_assets.py",
        "runtime_loaded": False,
        "categories": {key: len(value) for key, value in CATALOG.items()},
        "items": records,
    }
    (OUT / "manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    print(f"Generated {len(flat)} reference glyphs into {OUT}")


if __name__ == "__main__":
    main()
