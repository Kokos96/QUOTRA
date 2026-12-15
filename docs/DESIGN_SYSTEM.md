# QUOTRA Design System

## Color Tokens

### Dark Theme
| Token | Hex | Usage |
| :--- | :--- | :--- |
| `bg` | `#181A1D` | Flyout outer background |
| `surface` | `#222529` | Provider & setting cards |
| `hover` | `#2B2E33` | Interactive hover state |
| `border` | `#363A40` | Outer frame & focused borders |
| `text_primary` | `#F4F3F0` | Titles, main percentages |
| `text_secondary` | `#B6BAC2` | Window labels, values |
| `text_muted` | `#969CA6` | Timestamps, secondary notes |
| `success` | `#7DC8A0` | Normal quota (`26–100%`) |
| `warning` | `#E5B36E` | Low quota (`11–25%`), Stale |
| `critical` | `#FF837E` | Critical quota (`0–10%`), Errors |

### Light Theme
| Token | Hex | Usage |
| :--- | :--- | :--- |
| `bg` | `#F4F4F2` | Flyout outer background |
| `surface` | `#FFFFFF` | Provider & setting cards |
| `hover` | `#E8E9E7` | Interactive hover state |
| `border` | `#D8DADD` | Outer frame & dividers |
| `text_primary` | `#25282C` | Titles, main percentages |
| `text_secondary` | `#555C65` | Window labels, values |
| `text_muted` | `#6B7280` | Timestamps, secondary notes |
| `success` | `#287A51` | Normal quota (`26–100%`) |
| `warning` | `#9A610C` | Low quota (`11–25%`), Stale |
| `critical` | `#B93838` | Critical quota (`0–10%`), Errors |

## Typography & Geometry
- **Font**: `Segoe UI Variable` / `Segoe UI` (native Windows font with full Cyrillic support).
- **Icons**: True `tiny-skia` vector paths (`Refresh`, `Settings`, `Pin`, `Back`, `ChevronRight`, `Minus`, `Plus`, `Warning`) — zero missing-glyph boxes.
- **Logos**: Automatic switching between `QUOTRA_White.png` (dark surfaces) and `QUOTRA.png` (light surfaces).
- **Spacing**: `4 / 8 / 12 / 16 / 20 / 24 px` (DPI-scaled).
- **Radius**: `4 / 6 / 8 / 12 / 16 px` (DPI-scaled).
