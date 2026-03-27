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

"


Reason-SVG and CircuitLM frameworks 
1. The "Intermediate Representation" Strategy

LLMs are significantly better at generating TikZ (LaTeX) or Graphviz (DOT) code than raw SVG. These are "high-level" languages where the model simply says "connect Node A to Node B," and the layout engine handles the math.

    Technique: Ask the LLM to write the circuit in TikZ using the circuitikz library, then use a tool (like Pandoc or a LaTeX renderer) to convert it to SVG.

    Why it works: It offloads the spatial reasoning (wire routing, component spacing) to a deterministic engine.

2. "Drawing-with-Thought" (Modular Prompting)

Don't ask for the full SVG in one go. Instead, force the model to follow a "planning-before-execution" loop, often called LLM-Oriented Orchestration Prompting (LOOP).

    Step 1: Component List. "List every component and its required pin count."

    Step 2: Coordinate Mapping. "Define a 100×100 grid. Assign a center coordinate to each component."

    Step 3: Pin Definitions. "List the (x,y) coordinates for every pin relative to the component center."

    Step 4: SVG Assembly. "Now, write the SVG code connecting the (x,y) points identified in Step 3."

3. Component Grounding (Retrieval-Augmented Generation)

LLMs frequently "hallucinate" pinouts (e.g., giving an ESP32 thirty pins when it should have thirty-eight).

    Technique: Provide a JSON "Library" of components in your prompt.

    Example: "Use this definition for a NPN Transistor: {"name": "2N2222", "pins": {"B": [0,0], "C": [0,10], "E": [10,10]}}."

    Why it works: It fixes the "local" geometry of the component so the model only has to worry about the "global" wiring.

4. Constraint-Based Prompting

Instead of letting the model guess coordinates, give it geometric constraints.

    Prompting Tip: "Use a viewBox="0 0 500 500". Ensure all resistors are horizontal and exactly 40 units long. Ensure all wires only move in 90∘ angles (Manhattan routing)."

    Grouped Tags: Require the model to use <g> (group) tags for each component with a unique id. This makes it easier for you (or the AI) to debug specific parts of the circuit later.

5. The "Vision-Language" Loop

If you are using a multimodal model (like Gemini 3 or GPT-4o), use the "Show and Fix" method:

    Have the model generate the SVG.

    Render the SVG to an image and feed it back to the model.

    Ask: "Look at the junction between the battery and the LED. Are the lines actually touching? If not, provide the corrected SVG code."

Layout	Use TikZ / Circuitikz as an intermediate step.

"