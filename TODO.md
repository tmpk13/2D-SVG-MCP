- [ ] Add Graph-based Mapping

SVG and Code: Instead of describing a layout in prose, research shows models perform better when they use Scalable Vector Graphics (SVG) or Python code to "draw" the space. Code forces a coordinate-based logic that prose lacks.

Graph-based Mapping: LLMs communicating spatial relationships as Nodes (objects) and Edges (relative positions). This helps the model maintain "spatial consistency" (e.g., if A is north of B, then B must be south of A).

Textual Grid Encoding: Researchers have experimented with "reifying" space by using literal grids in the prompt (like a chessboard made of text) to help the model visualize boundaries.

Text grid
```
[  ][  ][B1][C1][  ]
[B1][  ][  ][  ][  ]
[A2][  ][  ][  ][  ]
[  ][  ][  ][  ][  ]
[  ][A2][A1][A-][A+]
```

