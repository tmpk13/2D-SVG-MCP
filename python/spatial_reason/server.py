"""MCP server for 2D spatial reasoning."""

from mcp.server.fastmcp import FastMCP

from spatial_reason._native import Board
from spatial_reason.components.registry import load_all_components
from spatial_reason.svg import render_board_svg

mcp = FastMCP("spatial-reason")

# Global board state
board = Board()
load_all_components(board)


@mcp.tool()
def list_component_types() -> str:
    """List all available component types with their dimensions and features."""
    type_names = board.list_component_types()
    if not type_names:
        return "No component types registered."

    lines = ["Available component types:", ""]
    for name in type_names:
        comp_def = board.get_component_def(name)
        features = comp_def.features
        feat_str = ", ".join(f.name for f in features) if features else "none"
        lines.append(
            f"  {name}: {comp_def.width_mm:.2f}mm x {comp_def.height_mm:.2f}mm "
            f"(features: {feat_str})"
        )
    return "\n".join(lines)


@mcp.tool()
def place_component(
    id: str,
    component_type: str,
    x_mm: float,
    y_mm: float,
    rotation: str = "R0",
) -> str:
    """Place a component at an absolute position on the board.

    Coordinates snap to the 0.25mm grid.
    Args:
        id: Unique identifier for this component (e.g., "R1", "U1")
        component_type: Type of component (use list_component_types to see options)
        x_mm: X position in millimeters
        y_mm: Y position in millimeters
        rotation: Rotation: "R0", "R90", "R180", "R270"
    """
    try:
        comp = board.place_absolute(id, component_type, x_mm, y_mm, rotation)
        return format_placed(comp)
    except ValueError as e:
        return str(e)


@mcp.tool()
def place_relative(
    id: str,
    component_type: str,
    anchor: str,
    side: str,
    margin_mm: float = 1.0,
    alignment: str = "center",
    rotation: str = "R0",
) -> str:
    """Place a component relative to an already-placed component.

    Args:
        id: Unique identifier for this component
        component_type: Type of component
        anchor: ID of the component to place relative to
        side: Which side of the anchor: "top", "bottom", "left", "right"
        margin_mm: Gap between edges in mm (default 1.0)
        alignment: Perpendicular alignment: "start", "center", "end"
        rotation: Rotation: "R0", "R90", "R180", "R270"
    """
    try:
        comp = board.place_relative(
            id, component_type, anchor, side, margin_mm, alignment, rotation
        )
        return format_placed(comp)
    except ValueError as e:
        return str(e)


@mcp.tool()
def place_aligned(
    id: str,
    component_type: str,
    feature: str,
    anchor: str,
    anchor_feature: str,
    rotation: str = "R0",
) -> str:
    """Place a component by aligning one of its features with a feature on another component.

    Args:
        id: Unique identifier for this component
        component_type: Type of component
        feature: Feature name on the component being placed
        anchor: ID of the component to align with
        anchor_feature: Feature name on the anchor component
        rotation: Rotation: "R0", "R90", "R180", "R270"
    """
    try:
        comp = board.place_feature_align(
            id, component_type, feature, anchor, anchor_feature, rotation
        )
        return format_placed(comp)
    except ValueError as e:
        return str(e)


@mcp.tool()
def remove_component(id: str) -> str:
    """Remove a placed component from the board.

    Args:
        id: ID of the component to remove
    """
    try:
        board.remove_component(id)
        return f"Removed component '{id}'."
    except ValueError as e:
        return str(e)


@mcp.tool()
def get_board_state() -> str:
    """Get the current board state: all placed components with positions and features."""
    components = board.export_components()
    if not components:
        return "Board is empty. No components placed."

    lines = [f"Board state ({len(components)} components):", ""]
    for comp in components:
        lines.append(
            f"  {comp.id} ({comp.type_name}): "
            f"pos=({comp.x_mm:.2f}, {comp.y_mm:.2f})mm "
            f"size={comp.width_mm:.2f}x{comp.height_mm:.2f}mm "
            f"rot={comp.rotation}"
        )
        for name, fx, fy in comp.features:
            lines.append(f"    {name}: ({fx:.2f}, {fy:.2f})mm")
    return "\n".join(lines)


@mcp.tool()
def render_svg(show_features: bool = True) -> str:
    """Render the current board state as an SVG string.

    Args:
        show_features: Whether to show feature points (pins, pads) on the SVG
    """
    return render_board_svg(board, show_features=show_features)


@mcp.tool()
def clear_board(width_mm: float | None = None, height_mm: float | None = None) -> str:
    """Clear all components from the board.

    Args:
        width_mm: Optional new board width in mm
        height_mm: Optional new board height in mm
    """
    board.clear(width_mm, height_mm)
    return "Board cleared."


def format_placed(comp) -> str:
    """Format a placed component for tool output."""
    lines = [
        f"Placed '{comp.id}' ({comp.type_name}):",
        f"  Position: ({comp.x_mm:.2f}, {comp.y_mm:.2f})mm",
        f"  Size: {comp.width_mm:.2f} x {comp.height_mm:.2f}mm",
        f"  Rotation: {comp.rotation}",
    ]
    if comp.features:
        lines.append("  Features:")
        for name, fx, fy in comp.features:
            lines.append(f"    {name}: ({fx:.2f}, {fy:.2f})mm")
    return "\n".join(lines)


def main():
    mcp.run()


if __name__ == "__main__":
    main()
