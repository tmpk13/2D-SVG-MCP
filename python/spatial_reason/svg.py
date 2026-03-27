"""SVG rendering for the spatial-reason board."""

from spatial_reason._native import Board
from spatial_reason.components.registry import get_svg_template


def render_board_svg(board: Board, show_features: bool = True) -> str:
    """Render the full board as an SVG string."""
    components = board.export_components()

    if not components:
        return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"></svg>'

    # Calculate viewBox from all component bounding boxes
    min_x = min(c.x_mm for c in components)
    min_y = min(c.y_mm for c in components)
    max_x = max(c.x_mm + c.width_mm for c in components)
    max_y = max(c.y_mm + c.height_mm for c in components)

    # Add padding
    pad = 2.0
    vb_x = min_x - pad
    vb_y = min_y - pad
    vb_w = (max_x - min_x) + 2 * pad
    vb_h = (max_y - min_y) + 2 * pad

    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" '
        f'viewBox="{vb_x:.2f} {vb_y:.2f} {vb_w:.2f} {vb_h:.2f}" '
        f'width="{vb_w:.2f}mm" height="{vb_h:.2f}mm">',
        "  <defs>",
        '    <style>',
        '      .component { fill: none; stroke: #333; stroke-width: 0.1; }',
        '      .component-label { font-size: 1px; fill: #666; text-anchor: middle; }',
        '      .feature-dot { fill: #e74c3c; }',
        '      .feature-label { font-size: 0.6px; fill: #e74c3c; text-anchor: start; }',
        '    </style>',
        "  </defs>",
    ]

    for comp in components:
        rotation_deg = {"R0": 0, "R90": 90, "R180": 180, "R270": 270}.get(
            comp.rotation, 0
        )

        # Try to load SVG template
        template = get_svg_template(comp.type_name)

        # Component group with transform
        cx = comp.x_mm + comp.width_mm / 2
        cy = comp.y_mm + comp.height_mm / 2

        parts.append(f'  <g id="{comp.id}">')

        if template:
            # Use SVG template, wrapped in a transform group
            # Templates are drawn at origin, so translate to position
            if rotation_deg:
                parts.append(
                    f'    <g transform="translate({cx:.2f},{cy:.2f}) '
                    f'rotate({rotation_deg}) '
                    f'translate({-comp.width_mm/2:.2f},{-comp.height_mm/2:.2f})">'
                )
            else:
                parts.append(
                    f'    <g transform="translate({comp.x_mm:.2f},{comp.y_mm:.2f})">'
                )
            parts.append(f"      {template.strip()}")
            parts.append("    </g>")
        else:
            # Fallback: draw a rectangle with label
            parts.append(
                f'    <rect class="component" '
                f'x="{comp.x_mm:.2f}" y="{comp.y_mm:.2f}" '
                f'width="{comp.width_mm:.2f}" height="{comp.height_mm:.2f}" />'
            )
            parts.append(
                f'    <text class="component-label" '
                f'x="{cx:.2f}" y="{cy:.2f}" '
                f'dominant-baseline="middle">{comp.id}</text>'
            )

        # Draw feature points
        if show_features:
            for name, fx, fy in comp.features:
                parts.append(
                    f'    <circle class="feature-dot" '
                    f'cx="{fx:.2f}" cy="{fy:.2f}" r="0.2" />'
                )
                parts.append(
                    f'    <text class="feature-label" '
                    f'x="{fx + 0.3:.2f}" y="{fy:.2f}" '
                    f'dominant-baseline="middle">{name}</text>'
                )

        parts.append("  </g>")

    parts.append("</svg>")
    return "\n".join(parts)
