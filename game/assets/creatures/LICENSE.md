# Creatures made with AssetGenerator

The `creature_*.glb` files here (farm sheep and pigs, the Redjaw gnolls, the house cat and its coats) were
made for Solvane with [ArndRosemeier/AssetGenerator](https://github.com/ArndRosemeier/AssetGenerator):
a concept picture drawn by an image model (Meta Muse through OpenRouter), turned into a mesh by
Hunyuan3D v3 (through fal.ai, whose terms give the outputs to the user for any use), then rigged
and animated by AssetGenerator's kit (`mesh.source` specs, `assets/specs/creature_*.json`).

They are Arnd Rosemeier's own work and ship with the game under the same terms as the rest of
this repository. Rebuild one with `python tools/ag.py generate <id>` in AssetGenerator.

The four [relic expedition creatures](README.md#relic-expeditions) are original procedural
models made with AssetGenerator from Solvane's own geometry and animation recipes.
They ship under the same terms as the rest of this repository.

The manta ray of the great reef (`creature_manta_ray.glb`) is made the same way as the creatures above.

The reef octopus is an original procedural asset created with Solvane's
`tools/creatures/reef_octopus.py`. It ships under the same terms as the rest of the repository.
