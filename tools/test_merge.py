"""Run with python3 -B tools/test_merge.py: merges in small repositories, with a stand-in for GitHub."""

import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import bump_version
import merge

BASE = "# Changelog\n\nAbout it.\n\n## 1.019 (2026-12-29)\n\n- Old.\n"


def own(heading: str, note: str) -> str:
    return BASE.replace("## 1.019", f"## {heading}\n\n- {note}\n\n## 1.019", 1)


class Github:
    """What merge.py asks of GitHub, done to the bare repository."""

    def __init__(self, test):
        self.test, self.marks, self.first = test, {}, None

    def api(self, path, method="GET", **fields):
        git = self.test.git
        if path.startswith("pulls/7/merge"):
            if self.first:  # somebody merges in the last moment
                self.first, late = None, self.first
                late()
                return 409, {"message": "Base branch was modified"}
            tree = git("rev-parse", f"{fields['sha']}^{{tree}}")
            made = git("commit-tree", tree, "-p", "origin/main", "-m", fields["commit_title"], "-m", fields["commit_message"])
            git("push", "-q", "origin", f"{made}:refs/heads/main")
            return 200, {"sha": made}
        if path.startswith("pulls/7"):
            return 200, {"state": "open", "merged": False, "title": "Better", "head": {"ref": "work"}}
        if path.startswith("statuses/"):
            self.marks[path.split("/")[1]] = fields["state"]
            return 201, {}
        if path.startswith("commits/"):
            state = self.marks.get(path.split("/")[1])
            return 200, [{"context": "check", "state": state, "created_at": "2099-01-01T00:00:00Z", "description": ""}] if state else []
        if path == "git/refs":
            git("push", "-q", "origin", f"{fields['sha']}:refs/heads/passed")
            return 201, {}
        if path == "git/refs/heads/passed":
            if not git("ls-remote", "origin", "passed"):
                return 422, {"message": "Reference does not exist"}
            done = subprocess.run(["git", "push", "-q", "origin", f"{fields['sha']}:refs/heads/passed"], cwd=merge.ROOT, capture_output=True)
            return (422, {"message": "Update is not a fast forward"}) if done.returncode else (200, {})
        raise AssertionError(path)


class MergeTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name) / "work"
        self.git("init", "-q", "--bare", "-b", "main", folder.name + "/hub", cwd=folder.name)
        self.git("clone", "-q", folder.name + "/hub", str(self.root), cwd=folder.name)
        self.github = Github(self)
        for p in (patch.multiple(merge, ROOT=self.root, api=self.github.api, CHECK=["true"]),
                  patch.object(merge.time, "sleep", lambda _: None), patch("builtins.print"),
                  patch.object(bump_version, "ROOT", self.root)):
            p.start()
            self.addCleanup(p.stop)
        self.git("config", "user.name", "T")
        self.git("config", "user.email", "t@example.com")
        self.save("main", BASE, "a")
        self.git("push", "-q", "origin", "HEAD:refs/heads/main")
        self.git("checkout", "-q", "-B", "work")

    def git(self, *args, cwd=None):
        return subprocess.run(["git", *args], cwd=cwd or self.root, check=True, capture_output=True, text=True).stdout.strip()

    def save(self, name, changelog, words):
        (self.root / "CHANGELOG.md").write_text(changelog)
        (self.root / "VERSION").write_text(f"{bump_version.newest(changelog)}\n")
        (self.root / f"{name}.txt").write_text(words)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", f"{name}\n\nCo-Authored-By: C <c@example.com>")

    def push_work(self):
        self.git("push", "-q", "origin", "HEAD:refs/heads/work")

    def someone_merges(self, version, name="other"):
        """Another change reaches main while this branch is at work."""
        here = self.git("rev-parse", "HEAD")
        self.git("fetch", "-q", "origin")
        self.git("checkout", "-q", "--detach", "origin/main")
        text = (self.root / "CHANGELOG.md").read_text()
        self.save(name, text.replace("## 1.", f"## {version} (2026-12-29)\n\n- Theirs.\n\n## 1.", 1), "b")
        self.git("push", "-q", "origin", "HEAD:refs/heads/main")
        self.git("checkout", "-q", "work")
        self.git("reset", "-q", "--hard", here)

    def on_main(self, path):
        self.git("fetch", "-q", "origin")
        return self.git("show", f"origin/main:{path}")

    def test_the_version_is_given_at_the_merge(self):
        self.save("mine", own("next", "Mine."), "c")
        self.push_work()
        self.someone_merges("1.020")
        merge.merge("7")
        self.assertEqual(self.on_main("VERSION"), "1.021")
        self.assertRegex(self.on_main("CHANGELOG.md"), r"(?s)About it\.\n\n## 1\.021 \(.{10}\)\n\n- Mine\.\n\n## 1\.020 .*Theirs\.\n\n## 1\.019")
        said = self.git("log", "-1", "--format=%B", "origin/main")
        self.assertIn("Better (1.021) (#7)", said)
        self.assertIn("- Mine.\n\nCo-Authored-By: C", said)
        self.assertEqual(self.on_main("mine.txt") + self.on_main("other.txt"), "cb")

    def test_a_number_picked_the_old_way_gives_way(self):
        self.save("mine", own("1.020 (2026-12-29)", "Mine."), "c")
        self.push_work()
        self.someone_merges("1.020")
        merge.merge("7")
        self.assertEqual(self.on_main("VERSION"), "1.021")
        self.assertEqual(self.on_main("CHANGELOG.md").count("- Mine."), 1)
        self.assertEqual(self.on_main("CHANGELOG.md").count("- Theirs."), 1)

    def test_a_merge_in_the_last_moment_starts_it_over(self):
        self.save("mine", own("next", "Mine."), "c")
        self.push_work()
        self.github.first = lambda: self.someone_merges("1.020")
        merge.merge("7")
        self.assertEqual(self.on_main("VERSION"), "1.021")
        self.assertEqual(self.on_main("CHANGELOG.md").count("- Mine."), 1)

    def test_a_real_conflict_leaves_the_branch_as_it_was(self):
        self.save("same", own("next", "Mine."), "c")
        self.push_work()
        self.someone_merges("1.020", "same")
        before = self.git("rev-parse", "HEAD")
        with self.assertRaisesRegex(merge.Stop, "same.txt"):
            merge.merge("7")
        self.assertEqual((self.git("rev-parse", "HEAD"), self.git("status", "--porcelain")), (before, ""))

    def test_it_says_when_the_changelog_is_silent_or_it_does_not_compile(self):
        self.save("mine", BASE, "c")
        self.push_work()
        with self.assertRaisesRegex(merge.Stop, "## next"):
            merge.merge("7")
        self.save("mine", own("next", "Mine."), "d")
        with patch.object(merge, "CHECK", ["false"]), self.assertRaisesRegex(merge.Stop, "does not compile"):
            merge.merge("7")
        self.assertEqual(self.on_main("VERSION"), "1.019")

    def test_a_green_check_moves_passed_and_a_red_one_does_not(self):
        with patch.object(merge, "CHECK", ["sh", "-c", "echo check: FAILED at fast tests; exit 1"]):
            self.assertEqual(merge.check(), 1)
        self.assertEqual(self.git("ls-remote", "origin", "passed"), "")
        self.assertEqual(merge.check(), 0)
        first = self.git("rev-parse", "origin/main")
        self.assertIn(first, self.git("ls-remote", "origin", "passed"))
        self.someone_merges("1.020")
        self.git("checkout", "-q", "work")
        merge.check()
        newer = self.git("rev-parse", "origin/main")
        merge.pass_on(first)  # an older check that ends late takes nothing back
        self.assertNotEqual(first, newer)
        self.assertIn(newer, self.git("ls-remote", "origin", "passed"))

    def test_files_changed_during_the_check_prove_nothing(self):
        with patch.object(merge, "CHECK", ["sh", "-c", "echo x > new.txt"]), self.assertRaisesRegex(merge.Stop, "files changed"):
            merge.check()
        self.assertEqual(list(self.github.marks.values()), ["error"])


if __name__ == "__main__":
    unittest.main()
