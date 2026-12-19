# Reads cargo llvm-lines' tables for build-cost.sh. With one, prints its total lines and functions. With two, the
# Forge's and the Forge's with one more full resource, prints the functions that the resource adds lines to, most
# first: each of Halogen's is a body that every resource compiles again.

import re
import sys

ROW = re.compile(r"^\s*(\d+)\s+\([^)]*\)\s+(\d+)\s+\([^)]*\)\s+(.+)$")
TOTAL = re.compile(r"^\s*(\d+)\s+(\d+)\s+\(TOTAL\)$")


def read(path):
    functions, total = {}, None
    with open(path, encoding="utf-8") as table:
        for line in table:
            if match := TOTAL.match(line):
                total = (int(match[1]), int(match[2]))
            elif match := ROW.match(line):
                functions[match[3]] = (int(match[1]), int(match[2]))
    return total, functions


def main(paths):
    total, before = read(paths[0])
    if len(paths) == 1:
        print(*total)
        return
    _, after = read(paths[1])
    added = []
    for name, (lines, copies) in after.items():
        was_lines, was_copies = before.get(name, (0, 0))
        if lines > was_lines:
            added.append((lines - was_lines, copies - was_copies, name))
    added.sort(reverse=True)
    print(f"{'Lines':>8} {'Copies':>7}  Function, what one more full resource adds")
    for lines, copies, name in added:
        print(f"{lines:>8} {copies:>7}  {name}")


if __name__ == "__main__":
    main(sys.argv[1:])
