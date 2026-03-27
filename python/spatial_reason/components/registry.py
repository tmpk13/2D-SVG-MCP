"""Component registry: loads component definitions and SVG templates."""

import json
from pathlib import Path

from spatial_reason._native import Board

LIBRARY_DIR = Path(__file__).parent / "library"


def load_all_components(board: Board) -> None:
    """Register all component definitions from the library directory."""
    for meta_path in LIBRARY_DIR.glob("*.json"):
        with open(meta_path) as f:
            meta = json.load(f)

        features = [
            (feat["name"], feat["x_mm"], feat["y_mm"])
            for feat in meta.get("features", [])
        ]

        board.register_component(
            type_name=meta["type_name"],
            width_mm=meta["width_mm"],
            height_mm=meta["height_mm"],
            features=features,
            svg_template_id=meta_path.stem,
        )


def get_svg_template(template_id: str) -> str | None:
    """Load an SVG template fragment by its template ID."""
    svg_path = LIBRARY_DIR / f"{template_id}.svg"
    if svg_path.exists():
        return svg_path.read_text()
    return None
