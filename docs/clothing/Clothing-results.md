# Clothing checks and remaining gaps

The earlier [code review](Actors-clipping-review.md) describes the initial risks. The clothing work is isolated on `codex/animated-fit` in each repository. The Actors branch builds on the deduplication branch. The game branch builds on Solvane's avatar branch.

## Actors viewer

[Earlier capture](Actors-waistband.jpg) · [Final smoke check](Actors-waistband-after.jpg)

The smoke test randomises the character before the detail comparison, so the two images are examples. Each individual strip uses one dressed character across all three levels. A separate controlled trial kept the same pose and body while varying only the inset at tucked points. Moving those points slightly inward removed visible triangular patches at the chest and reduced waistband overlap. The Crowd mesh keeps the fitted bind pose and uses the existing merged draw. The smoke check drew the entire scene in four calls at Crowd detail.

The clothing gate tested 91 outfits on each of two generated bodies in four poses, with sway off. The total measured crossings went from 889 to 887. The previous two-vertex tolerance remains. Four stored limits tightened and none increased. The female man-at-arms, plate knight and plague doctor measured one, two and two more crossings than their previous limits. Hood against robe and skin against shoes remain significant contributors. A crossing reported by the geometric meter may be hidden inside a lining.

A separate motion test advanced 120 frames with sway enabled in WebGL and the WebGPU material graph on a WebGL backend. Switching from an outfit with trousers under the hem to a skirt also changed the collision envelope. This exercises the response to animation. It does not measure native GPU frame times or cover the Epic MetaHuman viewer.

## Solvane starter outfit

The original second skin filter alone removed an additional 7,028 triangles from the human woman, 7,139 from the elf and 9,027 from the dwarf. These counts include skin fully covered by clothing.

An offline comparison projected the original body and the dressed meshes at 800 pixels per metre. It counted background samples inside the original skin silhouette between 5 cm and 105 cm above the model origin, in front, rear and two diagonal views. Six samples each of idle, walk and jog gave 72 views per base. The comparison used the same posed meshes in both cases and switched the original and revised triangle lists. The revision kept 5,631 additional skin triangles on the human, 5,734 on the elf and 7,462 on the dwarf. An earlier trial retained even more, but exposed an extra skin crossing at each human ankle in the robe kit. The final overlap rule requires two garments to cover the same complete triangle and one to extend across its neighbours. The count sums pixel samples across snapshots and views. It cannot be interpreted as a percentage of the body.

| Base | Previous | Revised | Reduction |
| --- | ---: | ---: | ---: |
| Human woman | 61,507 | 60,412 | 1.8% |
| Elf woman | 70,061 | 69,576 | 0.7% |
| Dwarf woman | 11,683 | 6,933 | 40.7% |
| Total | 143,251 | 136,921 | 4.4% |

All three used the exported base shape. The exact height and thigh settings from the user's session were not reproduced. The background check cannot see dark trousers through a tunic or identify a hole backed by another surface. The front walking views above 44 cm were unchanged on the human and elf. The specific left-thigh notch remains unconfirmed. Keep an eye on it during a native playthrough.

The new opt-in Engine diagnostic reports the worst uncovered area over the whole body in square centimetres. Its adaptive grid and four distinct viewing axes differ from the fixed lower-body comparison above. Use `GATE_EXPOSURE=1` with the Solvane clothing gate to collect it. The thresholded crossing and stretch counters still measure the original solver targets.

## Verification and integration order

- [Actors cleanup #145](https://github.com/ArndRosemeier/Actors/pull/145) precedes [Actors clothing #144](https://github.com/ArndRosemeier/Actors/pull/144). The second PR targets the cleanup branch. Review and land the cleanup first, then target the clothing change at main. All 20 focused tests passed. The standard local run passed all 351 assertions. Its independent timing guard rejected two unrelated tests at 117 ms and 103 ms in the last run. GitHub CI passed both PRs. The 100 ms limit is unchanged.
- [Engine #364](https://github.com/ArndRosemeier/Engine/pull/364) passed the essential suite, the 16 selected clothing checks, formatting and the workspace lint checks. The time-consuming 1,000-particle timing benchmark was excluded.
- [Solvane avatar #252](https://github.com/ArndRosemeier/Solvane/pull/252) precedes [Solvane clothing #262](https://github.com/ArndRosemeier/Solvane/pull/262). The latter targets the avatar branch and pins Engine commit `ab4ed62` and both wgpu patches together. If Engine is squash-merged, repin all three references to the merged commit before integrating the game. Twelve focused tests passed with the committed dependency revision. The manual gate used the same Engine source via a local path with cached wgpu dependencies.
- The Solvane clothing gate compared two human bases in five outfits apiece, six samples each of idle, walk and jog. All ten crossing and stretch reports matched the original results. The only counted crossings were hose through the robe, four on the female base and sixteen on the male. The new whole-body gap diagnostic still detected openings across the matrix. The other eighteen bases were outside this gate run.
