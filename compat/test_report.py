import json
import pathlib
import tempfile
import unittest

import report

BLOCKS = {"a": "o/a", "b": "o/b"}


def result(ok, rex="1.0", error=""):
    return {"rex": rex, "ok": ok, "error": error, "commit": "abcdef1234"}


class Report(unittest.TestCase):
    def test_reports_only_what_breaks(self):
        state = {}
        self.assertEqual(report.update(state, {"a": result(True), "b": result(False)}, "d"), [])
        broken = report.update(state, {"a": result(False, "1.1"), "b": result(False, "1.1")}, "d")
        self.assertEqual([name for name, _, _ in broken], ["a"])
        self.assertEqual(report.update(state, {"a": result(False, "1.1")}, "d"), [])
        text = report.table(state, BLOCKS)
        self.assertIn("| [a](https://github.com/o/a) | **fails** | works |", text)

    def test_trusts_nothing(self):
        with tempfile.TemporaryDirectory() as directory:
            for file, text in {
                "a.json": json.dumps({"name": "a", **result(False, error="x | `@you` [l](u)\n#")}),
                "b.json": json.dumps({"name": "a", **result(True)}),
                "c.json": json.dumps({"name": "c", **result(True)}),
                "d.json": "{",
            }.items():
                pathlib.Path(directory, file).write_text(text)
            found = report.read(directory, BLOCKS)
        self.assertEqual(list(found), ["a"])
        self.assertFalse(found["a"]["ok"])
        self.assertEqual(report.clean(found["a"]["error"]), "`x / '@you' [l](u) #`")


if __name__ == "__main__":
    unittest.main()
