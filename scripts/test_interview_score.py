#!/usr/bin/env python3
"""Tests for interview-score.py (V-07). Run: python3 scripts/test_interview_score.py"""
import contextlib
import importlib.util
import io
import os
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "interview-score.py"
HEADER = "org_code,date,staff_band,holds_usdc,would_hold_usdc,notes_code"


def load_script():
    spec = importlib.util.spec_from_file_location("interview_score", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


score = load_script()


def rows_for(answers, header=HEADER):
    """Build CSV lines: the header, then one valid-looking row per answer."""
    lines = [header]
    for index, answer in enumerate(answers, 1):
        lines.append(f"ORG-{index:02d},2027-01-{index:02d},10-49,no,{answer},N{index:02d}")
    return lines


def ten(yes, maybe=0):
    """Ten answers with the given number of yes and maybe; the rest are no."""
    return [score.YES] * yes + [score.MAYBE] * maybe + [score.NO] * (10 - yes - maybe)


class ScriptTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)

    def write(self, lines):
        path = os.path.join(self.tmp.name, "interviews.csv")
        with open(path, "w", encoding="utf-8", newline="\n") as handle:
            handle.write("\n".join(lines) + "\n")
        return path

    def run_script(self, lines):
        """Return (exit code, stdout, stderr) for a CSV built from lines."""
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = score.main([self.write(lines)])
        return code, out.getvalue(), err.getvalue()

    # Decision rule: 0, 1, 2 and 10 yes answers out of 10

    def test_zero_yes_stops(self):
        code, out, _ = self.run_script(rows_for(ten(0)))
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("Decision: STOP", out)
        self.assertIn("Counted: yes 0, maybe 0, no 10", out)

    def test_one_yes_stops(self):
        code, out, _ = self.run_script(rows_for(ten(1, maybe=9)))
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("Decision: STOP", out)
        self.assertIn("1 of 10 would hold purchasing funds in USDC", out)

    def test_two_yes_continues(self):
        code, out, _ = self.run_script(rows_for(ten(2)))
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("Decision: CONTINUE", out)
        self.assertIn("Counted: yes 2, maybe 0, no 8", out)

    def test_two_yes_with_many_maybes_changes(self):
        code, out, _ = self.run_script(rows_for(ten(2, maybe=3)))
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("Decision: CHANGE", out)
        self.assertIn("3 of 10 said maybe", out)

    def test_four_yes_with_many_maybes_continues(self):
        code, out, _ = self.run_script(rows_for(ten(4, maybe=6)))
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("Decision: CONTINUE", out)

    def test_ten_yes_continues(self):
        code, out, _ = self.run_script(rows_for(ten(10)))
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("Decision: CONTINUE", out)
        self.assertIn("Counted: yes 10, maybe 0, no 0", out)

    def test_only_clear_yes_counts(self):
        answers = ["YES", " Yes ", "y", "yes please", "maybe", "no", "no", "no", "no", "no", "no", "no"]
        code, out, _ = self.run_script(rows_for(answers))
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("line 4: would_hold_usdc is not yes, maybe or no", out)
        self.assertIn("line 5: would_hold_usdc is not yes, maybe or no", out)
        self.assertIn("Counted: yes 2, maybe 1, no 7", out)

    def test_only_first_ten_valid_rows_are_scored(self):
        code, out, _ = self.run_script(rows_for(ten(0) + [score.YES] * 5))
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("5 later ones were not counted", out)
        self.assertIn("Decision: STOP", out)

    # Not enough data

    def test_fewer_than_ten_is_not_enough_data(self):
        code, out, _ = self.run_script(rows_for([score.YES] * 9))
        self.assertEqual(code, score.EXIT_NOT_ENOUGH)
        self.assertIn("NOT ENOUGH DATA: 9 valid interviews; 10 are needed", out)
        self.assertNotIn("Decision:", out)

    def test_bad_rows_do_not_count_toward_ten(self):
        lines = rows_for(ten(2))
        lines[3] = "ORG-03,2027-01-03,10-49,no,,N03"
        code, out, _ = self.run_script(lines)
        self.assertEqual(code, score.EXIT_NOT_ENOUGH)
        self.assertIn("line 4: would_hold_usdc is blank", out)

    # Bad rows with line numbers

    def test_blank_answer_is_reported_with_line_number(self):
        lines = rows_for(ten(2)) + ["ORG-11,2027-01-11,10-49,no,,N11"]
        code, out, _ = self.run_script(lines)
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("Bad rows: 1", out)
        self.assertIn("line 12: would_hold_usdc is blank", out)
        self.assertIn("Valid interviews: 10", out)

    def test_blank_org_code_is_reported(self):
        lines = rows_for(ten(2)) + [",2027-01-11,10-49,no,yes,N11"]
        code, out, _ = self.run_script(lines)
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("line 12: org_code is blank", out)

    def test_duplicate_org_code_is_reported(self):
        lines = rows_for(ten(2)) + ["org-02,2027-01-11,10-49,no,yes,N11"]
        code, out, _ = self.run_script(lines)
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("line 12: duplicate org_code (first seen on line 3)", out)
        self.assertIn("Counted: yes 2, maybe 0, no 8", out)

    def test_wrong_column_count_and_empty_row_are_reported(self):
        lines = rows_for(ten(2)) + ["ORG-11,2027-01-11", ""]
        code, out, _ = self.run_script(lines)
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("line 12: expected 6 columns, found 2", out)
        self.assertIn("line 13: empty row", out)

    def test_unknown_holds_usdc_value_is_reported(self):
        lines = rows_for(ten(2)) + ["ORG-11,2027-01-11,10-49,sometimes,yes,N11"]
        code, out, _ = self.run_script(lines)
        self.assertEqual(code, score.EXIT_DECIDED)
        self.assertIn("line 12: holds_usdc is not yes, maybe or no", out)

    # Personal data

    def test_planted_email_stops_without_printing_it(self):
        lines = rows_for(ten(2))
        lines[5] = "ORG-05,2027-01-05,10-49,no,no,someone@example.org"
        code, out, err = self.run_script(lines)
        self.assertEqual(code, score.EXIT_PRIVATE)
        self.assertIn("line 6, column 6", err)
        self.assertNotIn("someone", out + err)
        self.assertNotIn("example.org", out + err)
        self.assertNotIn("Decision:", out)

    def test_capitalised_name_stops_without_printing_it(self):
        lines = rows_for(ten(2))
        lines[2] = "Jane Doe,2027-01-02,10-49,no,yes,N02"
        code, out, err = self.run_script(lines)
        self.assertEqual(code, score.EXIT_PRIVATE)
        self.assertIn("line 3, column 1", err)
        self.assertNotIn("Jane", out + err)
        self.assertNotIn("Doe", out + err)

    def test_personal_header_stops(self):
        header = HEADER.replace("notes_code", "contact_email")
        code, out, err = self.run_script(rows_for(ten(2), header=header))
        self.assertEqual(code, score.EXIT_PRIVATE)
        self.assertIn("column 6: the header looks like", err)
        self.assertNotIn("Decision:", out)

    # Usage errors and help

    def test_missing_required_column(self):
        header = HEADER.replace("would_hold_usdc", "answer")
        code, _, err = self.run_script(rows_for(ten(2), header=header))
        self.assertEqual(code, score.EXIT_USAGE)
        self.assertIn("missing column: would_hold_usdc", err)
        self.assertIn("unknown column: answer", err)

    def test_empty_file(self):
        code, _, err = self.run_script([])
        self.assertEqual(code, score.EXIT_USAGE)
        self.assertIn("empty", err)

    def test_missing_file(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            code = score.main([os.path.join(self.tmp.name, "absent.csv")])
        self.assertEqual(code, score.EXIT_USAGE)
        self.assertIn("cannot read the file", err.getvalue())

    def test_help_documents_the_columns(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), self.assertRaises(SystemExit) as raised:
            score.main(["--help"])
        self.assertEqual(raised.exception.code, 0)
        for column in score.REQUIRED + score.OPTIONAL:
            self.assertIn(column, out.getvalue())
        self.assertIn("STOP", out.getvalue())


class DecideTest(unittest.TestCase):
    def test_rule_boundaries(self):
        cases = [
            (ten(0), "STOP"), (ten(1), "STOP"), (ten(1, maybe=9), "STOP"),
            (ten(2), "CONTINUE"), (ten(2, maybe=2), "CONTINUE"), (ten(2, maybe=3), "CHANGE"),
            (ten(3, maybe=7), "CHANGE"), (ten(4, maybe=6), "CONTINUE"), (ten(10), "CONTINUE"),
        ]
        for answers, expected in cases:
            verdict, counts, reasons = score.decide(answers)
            self.assertEqual(verdict, expected, answers)
            self.assertEqual(sum(counts), 10)
            self.assertEqual(len(reasons), 2)


if __name__ == "__main__":
    unittest.main()
