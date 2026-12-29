#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <queue>
#include <sstream>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

// Direction constants: 0=Right, 1=Down, 2=Left, 3=Up
static constexpr int DR[] = {0, 1, 0, -1};
static constexpr int DC[] = {1, 0, -1, 0};

struct Connection {
    int id;
    std::vector<int> neighbors;
};

Connection parse_line(const std::string& line) {
    std::size_t dash = line.find('-');
    if (dash == std::string::npos) {
        throw std::runtime_error("Invalid line: missing '-': " + line);
    }
    int id = std::stoi(line.substr(0, dash));
    Connection c;
    c.id = id;

    std::istringstream rest(line.substr(dash + 1));
    std::string token;
    while (std::getline(rest, token, ',')) {
        if (!token.empty()) {
            c.neighbors.push_back(std::stoi(token));
        }
    }
    return c;
}

// Check if position (r,c) is within the grid
static bool in_bounds(int r, int c, int side) {
    return r >= 0 && r < side && c >= 0 && c < side;
}

// Check if (r1,c1) is orthogonally adjacent to (r2,c2)
static bool is_adjacent(int r1, int c1, int r2, int c2) {
    return std::abs(r1 - r2) + std::abs(c1 - c2) == 1;
}

// Assign grid coordinates using constraint propagation from a corner.
//
// Strategy:
//   1. Place the corner at (0,0).
//   2. Place the two neighbors of the corner at (0,1) and (1,0)
//      (or swapped, tried both orientations).
//   3. Iteratively place nodes that have exactly one consistent
//      unoccupied adjacent position given all their already-placed neighbors.
//
// Returns true on success.
static bool assign_coords(int corner_id,
                          const std::unordered_map<int, std::vector<int>>& adj,
                          int side,
                          int num_nodes,
                          std::unordered_map<int, std::pair<int, int>>& coords,
                          std::vector<std::vector<int>>& pos_to_node,
                          bool orientation) {
    coords.clear();
    pos_to_node.assign(side, std::vector<int>(side, -1));

    // corner_neighbors: the two neighbors of the corner
    const auto& corner_neighbors = adj.at(corner_id);
    if (corner_neighbors.size() != 2) return false;

    int n1 = corner_neighbors[0];
    int n2 = corner_neighbors[1];

    // If orientation is true: n1 -> (0,1) Right, n2 -> (1,0) Down
    // If orientation is false: n1 -> (1,0) Down, n2 -> (0,1) Right
    int a = orientation ? n1 : n2;
    int b = orientation ? n2 : n1;

    coords[corner_id] = {0, 0};
    pos_to_node[0][0] = corner_id;
    coords[a] = {0, 1};
    pos_to_node[0][1] = a;
    coords[b] = {1, 0};
    pos_to_node[1][0] = b;

    int placed = 3;  // corner + two initial neighbors

    // Iteratively place nodes using constraint propagation.
    // A node is "ready" if it has at least one placed neighbor AND
    // exactly one unoccupied position adjacent to a placed neighbor
    // is consistent with all its placed neighbors.
    bool progress = true;
    while (progress) {
        progress = false;

        for (const auto& [node_id, neighbors] : adj) {
            if (coords.count(node_id)) continue;

            // Find all unoccupied candidate positions adjacent to
            // any already-placed neighbor of this node.
            std::vector<std::pair<int, int>> candidates;

            for (int w : neighbors) {
                auto it_w = coords.find(w);
                if (it_w == coords.end()) continue;

                int wr = it_w->second.first;
                int wc = it_w->second.second;

                // Try the 4 orthogonal directions from w
                for (int d = 0; d < 4; ++d) {
                    int tr = wr + DR[d];
                    int tc = wc + DC[d];

                    if (!in_bounds(tr, tc, side)) continue;
                    if (pos_to_node[tr][tc] != -1) continue;

                    // Check if already in candidates
                    bool dup = false;
                    for (const auto& [cr, cc] : candidates) {
                        if (cr == tr && cc == tc) {
                            dup = true;
                            break;
                        }
                    }
                    if (dup) continue;

                    // Consistency: all other placed neighbors of node_id
                    // must be adjacent to (tr, tc)
                    bool consistent = true;
                    for (int v : neighbors) {
                        if (v == node_id) continue;
                        auto it_v = coords.find(v);
                        if (it_v == coords.end()) continue;

                        int vr = it_v->second.first;
                        int vc = it_v->second.second;
                        if (!is_adjacent(tr, tc, vr, vc)) {
                            consistent = false;
                            break;
                        }
                    }

                    if (consistent) {
                        candidates.push_back({tr, tc});
                        // Early exit: if more than one candidate, can't decide yet
                        if (candidates.size() > 1) break;
                    }
                }

                // If we already found more than one candidate, stop
                if (candidates.size() > 1) break;
            }

            // Only place if exactly one consistent candidate exists
            if (candidates.size() == 1) {
                auto [nr, nc] = candidates[0];
                coords[node_id] = {nr, nc};
                pos_to_node[nr][nc] = node_id;
                placed++;
                progress = true;
            }
        }
    }

    return placed == num_nodes;
}

int find_middle_light(const std::string& filename) {
    std::ifstream file(filename);
    if (!file.is_open()) {
        throw std::runtime_error("Cannot open file: " + filename);
    }

    // Build adjacency list (undirected graph)
    std::unordered_map<int, std::vector<int>> adj;
    std::unordered_set<int> node_set;

    std::string line;
    while (std::getline(file, line)) {
        if (line.empty()) continue;
        Connection conn = parse_line(line);
        node_set.insert(conn.id);
        if (adj.find(conn.id) == adj.end()) {
            adj[conn.id] = {};
        }
        for (int neighbor : conn.neighbors) {
            node_set.insert(neighbor);
            if (adj.find(neighbor) == adj.end()) {
                adj[neighbor] = {};
            }
            adj[conn.id].push_back(neighbor);
            adj[neighbor].push_back(conn.id);
        }
    }

    int num_nodes = static_cast<int>(node_set.size());
    int side = static_cast<int>(std::sqrt(static_cast<double>(num_nodes)));
    if (side * side != num_nodes) {
        throw std::runtime_error(
            "Grid is not square: " + std::to_string(num_nodes) + " lights");
    }

    // Find a corner: a node with exactly 2 neighbors (degree 2)
    int corner_id = -1;
    for (const auto& [id, neighbors] : adj) {
        if (static_cast<int>(neighbors.size()) == 2) {
            corner_id = id;
            break;
        }
    }
    if (corner_id == -1) {
        throw std::runtime_error("No corner found (no node with degree 2)");
    }

    std::unordered_map<int, std::pair<int, int>> coords;
    std::vector<std::vector<int>> pos_to_node(side, std::vector<int>(side, -1));

    // Try both orientations
    for (int attempt = 0; attempt < 2; ++attempt) {
        bool orientation = (attempt == 0);
        if (assign_coords(corner_id, adj, side, num_nodes,
                          coords, pos_to_node, orientation)) {
            int mid_id = pos_to_node[side / 2][side / 2];
            if (mid_id == -1) {
                throw std::runtime_error("Middle light not found");
            }
            return mid_id;
        }
    }

    throw std::runtime_error("Failed to assign grid coordinates");
}

int main(int argc, char* argv[]) {
    if (argc != 2) {
        std::cerr << "Usage: " << argv[0] << " <input_file>" << std::endl;
        return 1;
    }

    try {
        int result = find_middle_light(argv[1]);
        std::cout << result << std::endl;
    } catch (const std::exception& e) {
        std::cerr << "Error: " << e.what() << std::endl;
        return 1;
    }

    return 0;
}