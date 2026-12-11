import unittest

from valenport_hitches import hitches, summarize


def row(frame, interval, parked=0):
    return dict(frame=frame, interval_ms=interval, parked=parked, mesh_new=0,
                mesh_rebuild=0, update_ms=3, anim_ms=5, sync_ms=7, render_ms=11,
                between_ms=1)


LOG = """HITCH work=26.0ms wall=14.0ms frame=10 fps=60  phases update=3.0 anim=5.0 sync=7.0 render=11.0
  main thread on CPU: from update 3.0ms, from the ticks 4.0ms, from sync 6.0ms, from render 8.0ms
  engine       render.world 10.1, sync.batches 6.1, sync.meshes 1.0
HITCH work=26.0ms wall=30.0ms frame=11 fps=60  phases update=3.0 anim=5.0 sync=7.0 render=11.0
  engine       tick.animations 5.0
"""


class Analysis(unittest.TestCase):
    def test_overlap_and_threshold(self):
        rows = [row(9, 24.99), row(10, 30, 2), row(11, 25, 2), row(12, 31, 2)]
        lines = list(summarize(rows, hitches(LOG.splitlines())))
        for line in ("all | 3 | 11.0", "previous only | 1 | 6.0", "same frame | 2 | 5.0",
                     "full sync + parked change | 1 | 5.0", "  with animations >=5 ms | 1 | 0.0",
                     "CPU gap 1 0.00 1.00 1.00 3.00 n/a", "sync.batches | 1 | 5.0 | 6.1/6.1"):
            self.assertIn(line, lines)
        self.assertNotIn("sync.meshes", str(lines))

    def test_gap_is_not_a_neighbor(self):
        lines = list(summarize([row(10, 12), row(12, 30, 1)], hitches(LOG.splitlines())))
        self.assertIn("neither | 1 | 5.0", lines)
        self.assertIn("parked count changed | 0 | 0.0", lines)

    def test_mixed_or_invalid_input(self):
        with self.assertRaises(ValueError):
            hitches((LOG + LOG).splitlines())
        for rows in ([], [row(1, 25), row(1, 30)], [row(1, "nan")]):
            with self.assertRaises(ValueError):
                list(summarize(rows, {}))


if __name__ == "__main__":
    unittest.main()
