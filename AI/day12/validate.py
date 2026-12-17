"""Validation harness for the Day 12 room-expansion solver.

- `oracle`: expands the map literally (recursive expansions + mundane deploy)
  and runs a plain BFS. Only feasible for tiny maps (few expansions).
- `model`: the compressed-graph algorithm from solve.py (recursive 4x4 portal
  distance matrices + Dijkstra), with dynamic grid size.

Compares both for the 5x5 example and checks the off-by-one question:
model depth d corresponds to (d-1) recursive expansions + mundane deploy.
"""
import sys
from collections import deque
import heapq

HARD_INF = 10**30


def parse_input(filepath):
    with open(filepath) as f:
        lines = [l.rstrip('\n') for l in f.readlines()]
    rooms = {}
    i = 0
    while i < len(lines):
        if lines[i].startswith('Room "'):
            name = lines[i][6]
            i += 1
            while i < len(lines) and lines[i] == '':
                i += 1
            rec = []
            while i < len(lines) and lines[i] != '':
                rec.append(lines[i])
                i += 1
            while i < len(lines) and lines[i] == '':
                i += 1
            mund = []
            while i < len(lines) and lines[i] != '':
                mund.append(lines[i])
                i += 1
            rooms[name] = (rec, mund)
        else:
            i += 1
    return rooms


# ---------------------------------------------------------------- oracle

def oracle(rooms, expansions):
    """Literal expansion + BFS. returns fewest steps left column -> right column."""
    t_rec, _ = rooms['T']
    h = len(t_rec)
    # current map: list of strings of room names
    cur = list(t_rec)
    for _ in range(expansions):
        nxt = []
        for row in cur:
            block = []
            for a in range(h):
                line = []
                for ch in row:
                    line.append(rooms[ch][0][a])
                nxt.append(''.join(line))
        cur = nxt
    # mundane deploy
    grid = []
    for row in cur:
        for a in range(h):
            line = []
            for ch in row:
                line.extend(rooms[ch][1][a])
            grid.append(''.join(line))
    width = len(grid[0])
    # BFS from every '.' in leftmost column
    dist = {}
    q = deque()
    for r in range(len(grid)):
        if grid[r][0] == '.':
            dist[(r, 0)] = 0
            q.append((r, 0))
    best = None
    while q:
        r, c = q.popleft()
        d = dist[(r, c)]
        if c == width - 1:
            best = d
            break
        for dr, dc in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            nr, nc = r + dr, c + dc
            if 0 <= nr < len(grid) and 0 <= nc < width and grid[nr][nc] == '.' and (nr, nc) not in dist:
                dist[(nr, nc)] = d + 1
                q.append((nr, nc))
    return best


# ---------------------------------------------------------------- model

def model_levels(rooms, max_depth):
    """Returns list indexed by depth: depth 0 = mundane rooms, depth d = d-1... 
    depth d block = (d-1) expansions + mundane deploy. Each entry: dict
    name -> 4x4 distance matrix (min portal-to-portal distances)."""
    names = sorted(rooms)
    h = len(rooms[names[0]][1])
    idx = {n: i for i, n in enumerate(names)}

    # depth 0: BFS inside each mundane room between its 4 portals
    levels = []
    d0 = []
    for n in names:
        _, mund = rooms[n]
        portals = []
        for r in range(h):
            if mund[r][0] == '.':
                portals.append(('L', (r, 0)))
        for r in range(h):
            if mund[r][h - 1] == '.':
                portals.append(('R', (r, h - 1)))
        for c in range(h):
            if mund[0][c] == '.':
                portals.append(('T', (0, c)))
        for c in range(h):
            if mund[h - 1][c] == '.':
                portals.append(('B', (h - 1, c)))
        side_of = {'L': 0, 'R': 1, 'T': 2, 'B': 3}
        pos = [None] * 4
        for s, p in portals:
            pos[side_of[s]] = p
        # BFS from each portal
        dist = [[HARD_INF] * 4 for _ in range(4)]
        for s in range(4):
            seen = {pos[s]: 0}
            q = deque([pos[s]])
            while q:
                r, c = q.popleft()
                d = seen[(r, c)]
                for dr, dc in ((0, 1), (0, -1), (1, 0), (-1, 0)):
                    nr, nc = r + dr, c + dc
                    if 0 <= nr < h and 0 <= nc < h and mund[nr][nc] == '.' and (nr, nc) not in seen:
                        seen[(nr, nc)] = d + 1
                        q.append((nr, nc))
            for t in range(4):
                dist[s][t] = seen.get(pos[t], HARD_INF)
        d0.append(dist)
    levels.append(d0)

    # uniformity check: every room has identical single portal per side,
    # and L-coord == R-coord, T-coord == B-coord => all doorways align at every depth
    uniform = True
    for s in range(4):
        vals = set()
        for n in names:
            _, mund = rooms[n]
            if s == 0:
                vals.add(next(r for r in range(h) if mund[r][0] == '.'))
            elif s == 1:
                vals.add(next(r for r in range(h) if mund[r][h - 1] == '.'))
            elif s == 2:
                vals.add(next(c for c in range(h) if mund[0][c] == '.'))
            else:
                vals.add(next(c for c in range(h) if mund[h - 1][c] == '.'))
        if len(vals) != 1:
            uniform = False
    if uniform:
        # L must equal R and T must equal B for facing walls to align
        l = next(r for r in range(h) if rooms[names[0]][1][r][0] == '.')
        rr = next(r for r in range(h) if rooms[names[0]][1][r][h - 1] == '.')
        t = next(c for c in range(h) if rooms[names[0]][1][0][c] == '.')
        b = next(c for c in range(h) if rooms[names[0]][1][h - 1][c] == '.')
        if l != rr or t != b:
            uniform = False

    for d in range(1, max_depth + 1):
        prev = levels[-1]
        sub_size = h ** d
        cur = []
        for n in names:
            rec, _ = rooms[n]
            H = h
            num_nodes = H * H * 4
            adj = [[] for _ in range(num_nodes)]
            for i in range(H):
                for j in range(H):
                    y = idx[rec[i][j]]
                    pd = prev[y]
                    base = (i * H + j) * 4
                    for s in range(4):
                        for t in range(4):
                            if s != t and pd[s][t] < HARD_INF:
                                adj[base + s].append((base + t, pd[s][t]))
            if uniform:
                # every facing doorway aligns
                for i in range(H):
                    for j in range(H - 1):
                        a = (i * H + j) * 4 + 1
                        b = (i * H + j + 1) * 4 + 0
                        adj[a].append((b, 1))
                        adj[b].append((a, 1))
                for i in range(H - 1):
                    for j in range(H):
                        a = (i * H + j) * 4 + 3
                        b = ((i + 1) * H + j) * 4 + 2
                        adj[a].append((b, 1))
                        adj[b].append((a, 1))
            else:
                raise NotImplementedError('non-uniform portals not needed for these inputs')
            side_nodes = []
            for i in range(H):
                side_nodes.append((i * H + 0) * 4 + 0)  # L
            right = []
            for i in range(H):
                right.append((i * H + H - 1) * 4 + 1)  # R
            top = []
            for j in range(H):
                top.append((0 * H + j) * 4 + 2)  # T
            bottom = []
            for j in range(H):
                bottom.append(((H - 1) * H + j) * 4 + 3)  # B
            sides = [side_nodes, right, top, bottom]
            dm = [[HARD_INF] * 4 for _ in range(4)]
            for src in range(4):
                dist = [HARD_INF] * num_nodes
                pq = []
                for nd0 in sides[src]:
                    dist[nd0] = 0
                    heapq.heappush(pq, (0, nd0))
                while pq:
                    dd, u = heapq.heappop(pq)
                    if dd != dist[u]:
                        continue
                    for v, w in adj[u]:
                        ndd = dd + w
                        if ndd < dist[v]:
                            dist[v] = ndd
                            heapq.heappush(pq, (ndd, v))
                for dst in range(4):
                    dm[src][dst] = min(dist[x] for x in sides[dst])
            cur.append(dm)
        levels.append(cur)
    return levels, idx['T']


def main():
    fp = sys.argv[1] if len(sys.argv) > 1 else 'example-pt1.txt'
    rooms = parse_input(fp)
    max_depth = int(sys.argv[2]) if len(sys.argv) > 2 else 9
    levels, t_idx = model_levels(rooms, max_depth)
    print(f'file: {fp}')
    for d in range(1, max_depth + 1):
        ans = levels[d][t_idx][0][1]
        print(f'  model depth {d} (= {d - 1} expansions): L->R = {ans}')
    if 'example' in fp:
        for e in range(3):
            o = oracle(rooms, e)
            m = levels[e + 1][t_idx][0][1]
            status = 'OK' if o == m else 'MISMATCH'
            print(f'  oracle expansions={e}: {o}   model depth {e + 1}: {m}   {status}')
        print(f'  expected final (8 expansions, depth 9): 19472200')


if __name__ == '__main__':
    main()
