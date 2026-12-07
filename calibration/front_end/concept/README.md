# Front end concept views (M5, 2026-12-07)

Made from the description alone, before any code (AGENTS.md step 0). Model: meta/muse-image (OpenRouter),
16:9, 2048x1152 WebP, no input picture. Every prompt ends with the theme line:
"Style: brass orrery rings and dark iron astrolabe arcs holding pale cracked moon-shard glass panels with soft
inner light, thin elegant frames, Cinzel-like engraved serif titles, warm candle-gold and cool moonlight
palette. Crisp, legible, game-ready UI design, no real-world logos, short labels only."

- `create_a.webp`: the character creation screen (people ring, woman/man, class sigils, appearance sliders,
  hair and eye swatches, Random face, lore, name and Begin).
- `select_a.webp`: main menu and character select over a dusk coast with a ruined aqueduct.
- `pause_a.webp`: the in-game menu over the blurred world.

What they teach (composition, not a spec):
1. The character is the hero of every front-end screen: full body, centre, lit, at chest-height camera. The
   panels sit at the edges and never cover the body.
2. Creation: the people as a ring of medallions on the left (the orrery idea in miniature), body and class
   under it; appearance on the right as labelled sliders that show a value word (Heavy, Strong), then colour
   swatches and one Random face button; a short lore panel for the chosen people; name and a big Begin along
   the bottom. A brass dais and one large broken-glass ring behind the figure frame it.
3. Select: the real world behind the menu (our land at dusk), not a painted backdrop: saved characters as
   moon-glass cards (portrait, name, people, class, level), actions in their own column, Delete small and red.
4. Pause: one narrow panel in a ring, the world blurred behind (Engine depth of field), "Saved N minutes ago".
5. Too much: the gears and the frame around the whole screen. Chapter 05 wants thin frames; keep the gears out.
