# Crystal Visuals (`crystal_visuals`)

A clean-room Rust PvP & visual enhancement native mod for **Horizon 26.4.1**, combining requested PvP HUDs, viewmodel adjustments, shulker peek tooltips, custom overlays, and 3D world visuals in a single configurable package.

> [!WARNING]
> **Multiplayer Warning**
> The master toggle (`enabled`) and `fullbright_enabled` default to **`false`**. Some visual and combat HUD features (such as Fullbright, Target HUD, or Armor/Inventory overlays) may be restricted on third-party multiplayer servers. Always verify a server's allowed-mods policy before enabling them.

## Features

- **Fullbright:** Simple on/off toggle (default `false`) that enables full lightmap brightness via `game.renderer.fullbright` plus camera-local `ColoredLight` (respecting Horizon's `fullbright_held` restriction so it stays off on remote servers and LAN guests).
- **Hand Shaders (Native Mixin):** First-person hand and held-item shaders (`Glass`, `Chams`, `Invert`, `Glint`) with adjustable alpha and chroma cycling.
- **Armor Visual Style (Native Mixin):** Customizes player and worn armor layers (`Glass`, `Tinted`, `Chroma`, `Force Glint`, `Hidden`) with adjustable glass alpha.
- **ViewModel & Low Shield:** Independent main-hand and off-hand translation (`X`/`Y`/`Z`), rotation (`Pitch`/`Yaw`/`Roll`), and scale, plus lowered shield offset (`Low Shield`).
- **Low Fire:** Lowered, opacity-adjusted first-person fire overlay with color presets (`Vanilla`, `Soul Blue`, `Crimson`, `Emerald`, `Chroma`, `Hidden`).
- **Custom Block Outline:** Custom `BlockRim` highlight with adjustable width, chroma cycling, and translucent block-face fill quads.
- **3D World Visuals:**
  - **Jump Circles:** Double-ring expanding circles spawned on jump.
  - **Hit Particles:** World-space spark bursts spawned when a targeted entity takes damage.
- **Shulker Peek Tooltip:** 3x9 container and bundle preview grid rendered on item hover (`RenderTooltipPreEvent`).
- **PvP HUDs:**
  - **Inventory HUD:** Configurable 3x9 main inventory overlay with item counts, durability bars, position (`X`/`Y`), and scale.
  - **Armor Status HUD:** Armor pieces + off-hand with color-coded durability values.
  - **Combat Counters HUD:** Live counts for Totems, Golden Apples, Ender Pearls, and Arrows, with configurable scale and screen position (`X %` / `Y %`).
  - **Target HUD:** Compact floating card showing the targeted entity's name, live health bar, and distance, with configurable scale; clears immediately when the target dies or after ~800 ms when out of sight.

## Screenshots

<!-- Screenshots will be added here once provided -->
_Screenshots coming soon._

## Settings Reference

All settings are available under **Options > Mods > Crystal Visuals**:

| Category | Setting | Default | Notes |
| --- | --- | --- | --- |
| **Master** | `Enable Crystal Visuals` | `false` | Master toggle (multiplayer warning) |
| **Fullbright** | `Fullbright (Camera Light)` | `false` | On/off toggle (multiplayer warning) |
| **Hand Shaders** | `Hand Shader Mode` | `Glass` | `Off`, `Glass`, `Chams`, `Invert`, `Glint` |
| | `Hand Glass Alpha` / `Hand Chroma` | `135` / `false` | Opacity (`24..245`) & RGB cycle |
| **Armor** | `Armor Visual Style` | `Glass` | `Off`, `Glass`, `Tinted`, `Chroma`, `Force Glint`, `Hidden` |
| | `Armor Glass Alpha` | `125` | Opacity (`24..240`) |
| **ViewModel** | `Enable ViewModel` | `true` | Main/Off-hand `X/Y/Z`, `Scale`, `Pitch/Yaw/Roll` |
| | `Low Shield` / `Low Shield Y Offset` | `true` / `-0.35` | Lowers shield in off-hand |
| **Low Fire** | `Low Fire` / `Y` / `Opacity` / `Color` | `true` / `-0.38` / `0.70` / `Soul Blue` | `Vanilla`, `Soul Blue`, `Crimson`, `Emerald`, `Chroma`, `Hidden` |
| **Block Outline** | `Custom Block Outline` / `Width` / `Chroma` / `Fill Alpha` | `true` / `2.5` / `false` / `42` | `BlockRim` + translucent face fill |
| **3D Visuals** | `Jump Circles` / `Hit Particles` / `3D Visuals Chroma` | `true` / `true` / `true` | World-space lines & sparks |
| **Shulker & HUDs** | `Shulker Peek Tooltip` | `true` | 3x9 shulker & bundle tooltip grid |
| | `Inventory HUD` / `X` / `Y` / `Scale` | `true` / `10` / `10` / `1.0` | 3x9 inventory overlay |
| | `Armor Status HUD` | `true` | Bottom-right durability strip |
| | `Combat Counters HUD` / `Scale` / `X (%)` / `Y (%)` | `true` / `1.0` / `50` / `83` | Totem, Gapple, Pearl, Arrow counts |
| | `Target HUD` / `Scale` | `true` / `0.85` | Target name, health bar & distance |

## Attribution & Licensing

This project is licensed under the **MIT License** (see [`LICENSE`](LICENSE)).

### MIT-Licensed Ports

| Upstream Mod | Author | Repository | License |
| --- | --- | --- | --- |
| **View Model** | I-No-oNe | <https://github.com/I-No-oNe/View-Model> | MIT |
| **ShulkerBoxTooltip** | MisterPeModder | <https://github.com/MisterPeModder/ShulkerBoxTooltip> | MIT |
| **uku's Armor HUD** | uku3lig | <https://github.com/uku3lig/armor-hud> | MIT |

### Clean-Room Visual Inspiration

- **Soup Visual (formerly Soup API)** by **Padej_** (`Pa-dej`) — Visual concepts (hand shaders, glass armor, jump circles, hit sparks, low fire, inventory/target HUDs) are implemented as **100% original clean-room Rust code**. Zero source code, textures, shaders, models, sounds, icons, or language files were copied from Soup Visual, and this mod contains **zero telemetry and zero network calls**.

## Building & Testing

```bash
cargo test
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/crystal_visuals.hmod
```
