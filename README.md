# 2D-SVG-MCP

2D spatial reasoning MCP server for electronics component placement using SVGs.

## Architecture

- **Rust core** (via PyO3) — grid coordinates, bounding boxes, placement constraints, overlap detection, compiler-style error reporting
- **Python wrapper** — MCP server (FastMCP), SVG rendering, component registry

Everything is on a 0.25mm grid (integer ticks internally, no float comparison issues).

## Features

- Relative placement (top, bottom, left, right) with configurable margin and alignment
- Feature-to-feature alignment (e.g., align pin 5 of IC A with pin 1 of IC B)
- Rotation (R0, R90, R180, R270)
- Overlap detection — placement is rejected with a compiler-style error showing the overlap region and suggesting a fix
- Predefined electronics component library (resistors, capacitors, ICs, LEDs, connectors)

## Setup

```bash
uv sync
uv run maturin develop
```

## Usage

Run the MCP server:

```bash
uv run python -m spatial_reason.server
```

Or use the `.mcp.json` config with Claude Code.

## MCP Tools

| Tool | Description |
|------|-------------|
| `list_component_types` | Show available components with dimensions and pin/pad names |
| `place_first` | Place the first component at the origin (use once) |
| `place_relative` | Place relative to another component (side + margin + alignment) |
| `place_aligned` | Align a feature on one component with a feature on another |
| `remove_component` | Remove a placed component |
| `get_board_state` | List all placed components with positions and features |
| `render_svg` | Render the board as SVG |
| `clear_board` | Reset the board |

The LLM cannot set coordinates directly. The first component goes at the origin, and everything else is positioned relative to existing components.

## Component Library

- `resistor_0805` — 2.0 x 1.25mm, pads: pad_1, pad_2
- `capacitor_0805` — 2.0 x 1.25mm, pads: pad_1, pad_2
- `led_0805` — 2.0 x 1.25mm, pads: anode, cathode
- `ic_dip8` — 9.5 x 6.35mm, pins: pin_1 through pin_8
- `connector_2pin` — 5.08 x 2.54mm, pins: pin_1, pin_2

Add new components by placing a `.json` metadata file and `.svg` template in `python/spatial_reason/components/library/`.

## Error Reporting

Errors are formatted like Rust compiler diagnostics:

```
error[E001]: component overlap detected
  --> board
  |
  | placing "R2" (resistor_0805) at (5.00mm, 10.00mm) [...]
  | overlaps with "R1" (resistor_0805) at (4.00mm, 10.00mm) [...]
  |
  = overlap region: [...]
  = help: move "R2" at least 1.00mm to the right
```

## Future

- Path finding between component features
