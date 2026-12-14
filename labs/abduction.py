"""Finite abduction under an explicit toy maintenance model."""
import sys

# Bits: low coolant, fan stalled, scheduled test. Observation: alert.
def explains(s, rules):
    return any(s & body == body for body in rules)

def minimal(n, rules, forbidden):
    found = []
    for s in sorted(range(1 << n), key=int.bit_count):
        if any(s & b == b for b in forbidden) or not explains(s, rules):
            continue
        if not any(s & t == t for t in found):
            found.append(s)
    return sorted(found)

def test():
    for rm in range(256):
        rules = [i for i in range(8) if rm >> i & 1]
        for fm in range(8):
            forbidden = [i for k,i in enumerate((3,5,6)) if fm >> k & 1]
            good = {s for s in range(8)
                    if any(i | s == s for i in rules)
                    and all(i | s != s for i in forbidden)}
            oracle = sorted(s for s in good
                            if not any(t != s and t | s == s for t in good))
            assert minimal(3,rules,forbidden) == oracle

if __name__ == '__main__':
    if '--test' in sys.argv:
        test()
    else:
        print('minimal explanation masks:', minimal(3,[1,6],[5]))
