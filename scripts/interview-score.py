#!/usr/bin/env python3
"""Score anonymous interview results against the PRD stop signal (V-02, V-07).

  interview-score.py results.csv

Reads a CSV of anonymous interview results, counts the answers to
"would you hold purchasing funds in USDC?", and prints one fixed decision:
CONTINUE, CHANGE or STOP. The rule is fixed on purpose, so a bad result
cannot be explained away (docs/PRD.md section 9).
"""
import argparse
import csv
import re
import sys

YES, MAYBE, NO = "yes", "maybe", "no"
ANSWERS = (YES, MAYBE, NO)
REQUIRED = ("org_code", "would_hold_usdc")
OPTIONAL = ("date", "staff_band", "holds_usdc", "notes_code")

SAMPLE = 10          # the PRD stop signal is written for 10 interviews
MIN_YES = 2          # fewer clear yes answers than this is the stop signal
CHANGE_MAX_YES = 3   # 2 or 3 yes answers are barely above the stop signal
CHANGE_MIN_MAYBE = 3  # ... and this many maybes means interest is not firm

EXIT_DECIDED, EXIT_USAGE, EXIT_NOT_ENOUGH, EXIT_PRIVATE = 0, 1, 2, 3

PRIVATE_HEADER = re.compile(r"name|email|phone|contact|@", re.I)
PRIVATE_VALUE = re.compile(r"@|\b[A-Z][a-z]+ [A-Z][a-z]+\b")

COLUMNS = """\
CSV columns (header row first, one row per interviewed organization):
  org_code         required  anonymous code such as ORG-01, never a name
  would_hold_usdc  required  yes, maybe or no. Only a clear "yes" counts
  date             optional  interview date, such as 2027-01-15
  staff_band       optional  size band, such as 1-9, 10-49 or 50+
  holds_usdc       optional  yes, maybe or no: does it hold USDC today
  notes_code       optional  reference to notes kept elsewhere, such as N07

Never put names, emails, phone numbers or free text in the file. The script
refuses a file that looks like it holds personal data and prints no values.

Decision rule (fixed, from docs/PRD.md section 9):
  valid interviews < 10          NOT ENOUGH DATA, exit 2
  clear yes < 2 of the first 10  STOP
  yes is 2 or 3 and maybe >= 3   CHANGE: interest is thin and not firm
  otherwise                      CONTINUE
Only the first 10 valid interviews, in file order, are scored.

Bad rows are listed with their line number and are not counted: a blank or
unknown answer, a blank org_code, a repeated org_code (the first row counts)
or a wrong number of columns.

Exit codes: 0 decided, 1 usage or file error, 2 not enough data,
3 the file seems to contain personal data.
"""


def build_parser():
    parser = argparse.ArgumentParser(
        description="Score anonymous interview results against the PRD stop signal.",
        epilog=COLUMNS, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("csv", help="path to the interview results CSV")
    return parser


def read_rows(path):
    """Return (header, [(line_number, cells), ...]). header is None or [] if the file is empty."""
    with open(path, newline="", encoding="utf-8-sig") as handle:
        reader = csv.reader(handle)
        header = next(reader, None)
        rows = [(reader.line_num, [cell.strip() for cell in row]) for row in reader]
    if header is not None:
        header = [cell.strip() for cell in header]
    return header, rows


def find_private(header, rows):
    """Describe cells that look like personal data, without repeating any text."""
    found = []
    for index, name in enumerate(header, 1):
        if PRIVATE_HEADER.search(name):
            found.append(f"column {index}: the header looks like a name, email or contact field")
    for line, row in rows:
        for index, cell in enumerate(row, 1):
            if PRIVATE_VALUE.search(cell):
                found.append(f"line {line}, column {index}: the value looks like a name or email")
    return found


def check_header(header):
    """Return (lower-case column names, errors)."""
    names = [name.lower() for name in header]
    errors = [f"missing column: {name}" for name in REQUIRED if name not in names]
    errors += [f"unknown column: {name}" for name in names if name not in REQUIRED + OPTIONAL]
    errors += [f"repeated column: {name}" for name in set(names) if names.count(name) > 1]
    return names, errors


def parse_rows(names, rows):
    """Return (answers of valid interviews in file order, problems with line numbers)."""
    column = {name: index for index, name in enumerate(names)}
    seen = {}
    answers, problems = [], []
    for line, row in rows:
        if not any(row):
            problems.append(f"line {line}: empty row")
            continue
        if len(row) != len(names):
            problems.append(f"line {line}: expected {len(names)} columns, found {len(row)}")
            continue
        errors = []
        org = row[column["org_code"]].lower()
        if not org:
            errors.append("org_code is blank")
        elif org in seen:
            errors.append(f"duplicate org_code (first seen on line {seen[org]})")
        else:
            seen[org] = line
        answer = row[column["would_hold_usdc"]].lower()
        if not answer:
            errors.append("would_hold_usdc is blank")
        elif answer not in ANSWERS:
            errors.append("would_hold_usdc is not yes, maybe or no")
        if "holds_usdc" in column:
            holds = row[column["holds_usdc"]].lower()
            if holds and holds not in ANSWERS:
                errors.append("holds_usdc is not yes, maybe or no")
        if errors:
            problems.append(f"line {line}: " + "; ".join(errors))
        else:
            answers.append(answer)
    return answers, problems


def decide(answers):
    """Apply the fixed rule to the first SAMPLE answers. Return (verdict, counts, reasons)."""
    sample = answers[:SAMPLE]
    yes, maybe, no = (sample.count(value) for value in ANSWERS)
    reasons = [f"{yes} of {len(sample)} would hold purchasing funds in USDC; "
               f"the stop signal is fewer than {MIN_YES}"]
    if yes < MIN_YES:
        verdict = "STOP"
        reasons.append("pause the build and revisit the customer or funding method (PRD section 9)")
    elif yes <= CHANGE_MAX_YES and maybe >= CHANGE_MIN_MAYBE:
        verdict = "CHANGE"
        reasons.append(f"{maybe} of {len(sample)} said maybe: interest is thin and not firm; "
                       "change the offer or the customer before building more")
    else:
        verdict = "CONTINUE"
        reasons.append("the stop signal did not fire")
    return verdict, (yes, maybe, no), reasons


def report(answers, problems):
    """Print the scorecard. Return the exit code."""
    print(f"Valid interviews: {len(answers)}")
    print(f"Bad rows: {len(problems)}")
    for problem in problems:
        print("  " + problem)
    if len(answers) < SAMPLE:
        print(f"NOT ENOUGH DATA: {len(answers)} valid interviews; {SAMPLE} are needed to decide")
        return EXIT_NOT_ENOUGH
    if len(answers) > SAMPLE:
        print(f"Scored the first {SAMPLE} valid interviews in file order; "
              f"{len(answers) - SAMPLE} later ones were not counted")
    verdict, (yes, maybe, no), reasons = decide(answers)
    print(f"Counted: yes {yes}, maybe {maybe}, no {no}")
    print(f"Decision: {verdict}")
    for reason in reasons:
        print("  - " + reason)
    return EXIT_DECIDED


def main(argv=None):
    args = build_parser().parse_args(argv)
    try:
        header, rows = read_rows(args.csv)
    except OSError as err:
        print(f"ERROR: cannot read the file: {err.strerror}", file=sys.stderr)
        return EXIT_USAGE
    except (UnicodeDecodeError, csv.Error):
        print("ERROR: the file is not a UTF-8 CSV", file=sys.stderr)
        return EXIT_USAGE
    if not header:
        print("ERROR: the file is empty", file=sys.stderr)
        return EXIT_USAGE
    private = find_private(header, rows)
    if private:
        print("ERROR: the file seems to contain names or emails. Interview data must be "
              "anonymous. Remove the personal data and run again.", file=sys.stderr)
        for item in private:
            print("  " + item, file=sys.stderr)
        return EXIT_PRIVATE
    names, errors = check_header(header)
    if errors:
        for error in errors:
            print("ERROR:", error, file=sys.stderr)
        return EXIT_USAGE
    answers, problems = parse_rows(names, rows)
    return report(answers, problems)


if __name__ == "__main__":
    sys.exit(main())
