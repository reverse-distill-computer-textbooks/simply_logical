"""Finite directed routing with nonnegative edge costs."""
from heapq import heappush, heappop
import sys

def astar(g, h):
    goal = len(g) - 1
    best = {0: 0}
    queue = [(h[0], 0, 0)]
    while queue:
        _, cost, node = heappop(queue)
        if cost != best[node]:
            continue
        if node == goal:
            return cost
        for dest, weight in g[node]:
            new = cost + weight
            if dest not in best or new < best[dest]:
                best[dest] = new
                heappush(queue, (new + h[dest], new, dest))
    return None

def oracle(g, start):
    """Dense Dijkstra, independent of priority-queue logic."""
    dist = [float('inf')] * len(g)
    dist[start] = 0
    remaining = set(range(len(g)))
    while remaining:
        n = min(remaining, key=dist.__getitem__)
        remaining.remove(n)
        for v, w in g[n]:
            dist[v] = min(dist[v], dist[n] + w)
    return dist[-1]

def test():
    edges = [(0,1,4),(0,2,1),(2,1,1),(1,3,4),(2,3,8),(1,2,0),(3,0,2)]
    for mask in range(128):
        g = [[] for _ in range(4)]
        for i, (u,v,w) in enumerate(edges):
            if mask >> i & 1:
                g[u].append((v,w))
        exact = [oracle(g,s) for s in range(4)]
        for hide in range(8):
            h = [int(d) if d != float('inf') and not (hide >> i & 1) else 0
                 for i,d in enumerate(exact)]
            assert astar(g,h) == (None if exact[0] == float('inf') else exact[0])
    assert astar(DEMO, [0,0,5,0]) == 6

DEMO = [[(1,4),(2,1)],[(3,4)],[(1,1),(3,8)],[]]
if __name__ == '__main__':
    if '--test' in sys.argv:
        test()
    else:
        print('minimum maintenance route cost:', astar(DEMO,[0,0,5,0]))
