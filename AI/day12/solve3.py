import sys
from collections import deque
import heapq

size = 0

def parse_input(filepath) -> (int, list):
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
            # get the width of the room
            size = len(lines[i])
            for _ in range(size):
                rec.append(lines[i])
                i += 1
            while i < len(lines) and lines[i] == '':
                i += 1
            mund = []
            for _ in range(size):
                mund.append(lines[i])
                i += 1
            while i < len(lines) and lines[i] == '':
                i += 1
            rooms[name] = (rec, mund)
        else:
            i += 1
    return size, rooms

dirs = [(0,1),(0,-1),(1,0),(-1,0)]

def bfs_19(grid, start_positions):
    H = size
    INF = 10**18
    dist = [[INF]*H for _ in range(H)]
    q = deque()
    for r,c in start_positions:
        dist[r][c] = 0
        q.append((r,c))
    while q:
        r,c = q.popleft()
        d = dist[r][c]
        for dr, dc in dirs:
            nr, nc = r+dr, c+dc
            if 0 <= nr < H and 0 <= nc < H and grid[nr][nc] == '.' and dist[nr][nc] > d+1:
                dist[nr][nc] = d+1
                q.append((nr,nc))
    return dist

def compute_depth0(rooms):
    data = {}
    H = size
    for name, (rec, mund) in rooms.items():
        left_pos = None
        right_pos = None
        top_pos = None
        bottom_pos = None
        for r in range(H):
            if mund[r][0] == '.':
                left_pos = (r, 0)
            if mund[r][H-1] == '.':
                right_pos = (r, H-1)
        for c in range(H):
            if mund[0][c] == '.':
                top_pos = (0, c)
            if mund[H-1][c] == '.':
                bottom_pos = (H-1, c)
        portals = [left_pos, right_pos, top_pos, bottom_pos]
        dists = [[0]*4 for _ in range(4)]
        for i in range(4):
            dist_grid = bfs_19(mund, [portals[i]])
            for j in range(4):
                r,c = portals[j]
                dists[i][j] = dist_grid[r][c]
        data[name] = {
            'dist': dists,
        }
    return data

def compute_depth(d, rooms, prev_data):
    H = size
    data = {}
    for name, (rec, mund) in rooms.items():
        num_sub_nodes = H * H * 4
        total_nodes = num_sub_nodes + 4
        adj = [[] for _ in range(total_nodes)]

        # internal edges for each sub-block
        for i in range(H):
            for j in range(H):
                sub_name = rec[i][j]
                sub = prev_data[sub_name]
                sub_dist = sub['dist']
                base = (i * H + j) * 4
                for s in range(4):
                    for t in range(4):
                        if s == t:
                            continue
                        w = sub_dist[s][t]
                        if w < 10**18:
                            adj[base + s].append((base + t, w))

        # adjacency edges between neighboring sub-blocks (always aligned)
        # horizontal
        for i in range(H):
            for j in range(H-1):
                node_left = (i*H + j)*4 + 1  # right side of left
                node_right = (i*H + j+1)*4 + 0  # left side of right
                adj[node_left].append((node_right, 1))
                adj[node_right].append((node_left, 1))
        # vertical
        for i in range(H-1):
            for j in range(H):
                node_top = (i*H + j)*4 + 3  # bottom side of top
                node_bottom = ((i+1)*H + j)*4 + 2  # top side of bottom
                adj[node_top].append((node_bottom, 1))
                adj[node_bottom].append((node_top, 1))

        # connect whole block side nodes
        whole_base = num_sub_nodes
        # left
        for i in range(H):
            j = 0
            node = (i*H + j)*4 + 0
            adj[whole_base + 0].append((node, 0))
            adj[node].append((whole_base + 0, 0))
        # right
        for i in range(H):
            j = H-1
            node = (i*H + j)*4 + 1
            adj[whole_base + 1].append((node, 0))
            adj[node].append((whole_base + 1, 0))
        # top
        for j in range(H):
            i = 0
            node = (i*H + j)*4 + 2
            adj[whole_base + 2].append((node, 0))
            adj[node].append((whole_base + 2, 0))
        # bottom
        for j in range(H):
            i = H-1
            node = (i*H + j)*4 + 3
            adj[whole_base + 3].append((node, 0))
            adj[node].append((whole_base + 3, 0))

        # compute distances from each whole block side node
        INF = 10**30
        def dijkstra(source):
            dist = [INF] * total_nodes
            dist[source] = 0
            pq = [(0, source)]
            while pq:
                d, u = heapq.heappop(pq)
                if d != dist[u]:
                    continue
                for v, w in adj[u]:
                    nd = d + w
                    if nd < dist[v]:
                        dist[v] = nd
                        heapq.heappush(pq, (nd, v))
            return dist

        dist_matrix = [[INF]*4 for _ in range(4)]
        for src in range(4):
            d = dijkstra(whole_base + src)
            for dst in range(4):
                dist_matrix[src][dst] = d[whole_base + dst]

        data[name] = {
            'dist': dist_matrix,
        }
    return data

def main():
    global size
    size, rooms = parse_input(sys.argv[1])
    data_depth = [None]
    data_depth.append(compute_depth0(rooms))
    for d in range(1, 10):
        prev = data_depth[-1]
        cur = compute_depth(d, rooms, prev)
        data_depth.append(cur)
    answer = data_depth[10]['T']['dist'][0][1]
    print(answer)

if __name__ == '__main__':
    main()
