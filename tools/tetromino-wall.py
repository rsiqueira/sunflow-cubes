"""Build a studio wall behind the original tetromino exhibit."""
from pathlib import Path
import sys

# Edge-connected cells with the same letter form one stone, bottom row first.
rows = """
AAACDDBBBDDDDAAAADDAAAABBCAA
BACCCDABCCCCBBBCCCDDCCCCBCAA
BBAAADAAABAABAADDCBBBBEEBCCD
ABACEEEBBBAACAABDAAADDDEAADD
ACCCBEAAAABCCBBBDBBADAAEAADC
AABBBCDDDBBBCDCCCBBCCCAACBBC
BCAACCBBDAADDDABCAACAABBCBBC
BCAACBBCAABBBBABAACAABBCCAAC
BCCBAAACCCAACAABBCCCDDDDABAA
BAABBBADBAABCCCAAAABBBBAABBC
AACCCDDDBBCBBBDDCCCCDDCCADBC
BBBBCAAAABCCCDDBBBBDDCCDDDCC
""".split()
print(Path("exemplos/novos/tetrominos.es").read_text())
if sys.argv[1] == "plaster":
    print("{ y 106 z 37.5 color #8a8580 s 300 2 75 } box")
elif sys.argv[1] == "wall":
    print("{ y 110 z 48 color #575451 s 224 2 96 } box")
    surfaces = dict(A=("#87827d", 3), B=("#928d88", 4.5), C=("#7f7a75", 2), D=("#8a8580", 4), E=("#827d78", 2.5))
    for z, row in enumerate(rows):
        for x, key in enumerate(row):
            color, depth = surfaces[key]
            # Inset only the outer edges. Internal faces meet without a joint.
            left = x * 8 - 112 + (0.11 if not x or row[x-1] != key else 0)
            right = x * 8 - 104 - (0.11 if x+1 == len(row) or row[x+1] != key else 0)
            bottom = z * 8 + (0.11 if z and rows[z-1][x] != key else 0)
            top = z * 8 + 8 - (0.11 if z+1 == len(rows) or rows[z+1][x] != key else 0)
            print(f"{{ x {(left+right)/2:g} y {109-depth/2:g} z {(bottom+top)/2:g} color {color} "
                  f"s {right-left:g} {depth:g} {top-bottom:g} }} box")
else:
    sys.exit("Expected plaster or wall")
