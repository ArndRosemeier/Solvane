# Town services: shots and portraits

- `pc/death/`, `pc/services/`: PyrionDesktop verify runs of `SOLVANE_DEMO=death` and
  `SOLVANE_DEMO=services SOLVANE_START=valenport` (docs/TESTING.md).
- The 26 service people's portraits (`game/ui/img/portraits/services/<id>.webp`, 256 px) were
  painted by Meta Muse (`meta/muse-image` through OpenRouter, 2026-12-12) from their name, title,
  people and role; the prompt is in `portraits_prompt.py`. The service and bank windows use them,
  and fall back to the people portrait for a person without one.
- Concepts of the windows: project files `town-services/concept/`.
