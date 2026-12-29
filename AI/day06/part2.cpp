#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <fstream>
#include <functional>
#include <iostream>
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

static bool in_bounds(int r, int c, int side) {
    return r >= 0 && r < side && c >= 0 && c < side;
}

static bool is_adjacent(int r1, int c1, int r2, int c2) {
    return std::abs(r1 - r2) + std::abs(c1 - c2) == 1;
}

// Assign grid coordinates using constraint propagation from a corner.
static bool assign_coords(int corner_id,
                          const std::unordered_map<int, std::vector<int>>& adj,
                          int side,
                          int num_nodes,
                          std::unordered_map<int, std::pair<int, int>>& coords,
                          std::vector<std::vector<int>>& pos_to_node,
                          bool orientation) {
    coords.clear();
    pos_to_node.assign(side, std::vector<int>(side, -1));

    const auto& corner_neighbors = adj.at(corner_id);
    if (corner_neighbors.size() != 2) return false;

    int n1 = corner_neighbors[0];
    int n2 = corner_neighbors[1];

    int a = orientation ? n1 : n2;
    int b = orientation ? n2 : n1;

    coords[corner_id] = {0, 0};
    pos_to_node[0][0] = corner_id;
    coords[a] = {0, 1};
    pos_to_node[0][1] = a;
    coords[b] = {1, 0};
    pos_to_node[1][0] = b;

    int placed = 3;

    bool progress = true;
    while (progress) {
        progress = false;

        for (const auto& [node_id, neighbors] : adj) {
            if (coords.count(node_id)) continue;

            std::vector<std::pair<int, int>> candidates;

            for (int w : neighbors) {
                auto it_w = coords.find(w);
                if (it_w == coords.end()) continue;

                int wr = it_w->second.first;
                int wc = it_w->second.second;

                for (int d = 0; d < 4; ++d) {
                    int tr = wr + DR[d];
                    int tc = wc + DC[d];

                    if (!in_bounds(tr, tc, side)) continue;
                    if (pos_to_node[tr][tc] != -1) continue;

                    bool dup = false;
                    for (const auto& [cr, cc] : candidates) {
                        if (cr == tr && cc == tc) {
                            dup = true;
                            break;
                        }
                    }
                    if (dup) continue;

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
                        if (candidates.size() > 1) break;
                    }
                }

                if (candidates.size() > 1) break;
            }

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

// Build the graph from the input file
static void build_graph(const std::string& filename,
                        std::unordered_map<int, std::vector<int>>& adj,
                        std::unordered_set<int>& node_set) {
    std::ifstream file(filename);
    if (!file.is_open()) {
        throw std::runtime_error("Cannot open file: " + filename);
    }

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
}

// Transform types: 8 symmetries of a square
enum class Transform {
    Identity,
    Rot90,       // 90° clockwise
    Rot180,      // 180°
    Rot270,      // 270° clockwise (= 90° counter-clockwise)
    FlipH,       // Horizontal flip (mirror columns)
    FlipV,       // Vertical flip (mirror rows)
    Rot90FlipH,  // 90° CW then horizontal flip
    Rot270FlipH  // 270° CW then horizontal flip
};

struct TransformFunc {
    const char* name;
    std::function<std::pair<int, int>(int, int, int)> apply;
};

static std::vector<TransformFunc> get_transforms() {
    return {
        {"Identity",  [](int r, int c, int) { return std::make_pair(r, c); }},
        {"Rot90",     [](int r, int c, int s) { return std::make_pair(c, s - 1 - r); }},
        {"Rot180",    [](int r, int c, int s) { return std::make_pair(s - 1 - r, s - 1 - c); }},
        {"Rot270",    [](int r, int c, int s) { return std::make_pair(s - 1 - c, r); }},
        {"FlipH",     [](int r, int c, int s) { return std::make_pair(r, s - 1 - c); }},
        {"FlipV",     [](int r, int c, int s) { return std::make_pair(s - 1 - r, c); }},
        {"Rot90FlipH",  [](int r, int c, int s) { return std::make_pair(s - 1 - c, s - 1 - r); }},
        {"Rot270FlipH", [](int r, int c, int) { return std::make_pair(c, r); }},
    };
}

// Part 2: Find coordinates of light 2026 after applying the correct
// rotation/flip transformation determined by three known light positions.
static std::pair<int, int> find_light_2026_coords(const std::string& filename) {
    std::unordered_map<int, std::vector<int>> adj;
    std::unordered_set<int> node_set;
    build_graph(filename, adj, node_set);

    int num_nodes = static_cast<int>(node_set.size());
    int side = static_cast<int>(std::sqrt(static_cast<double>(num_nodes)));
    if (side * side != num_nodes) {
        throw std::runtime_error("Grid is not square: " + std::to_string(num_nodes) + " lights");
    }

    // Find a corner and assign grid coordinates
    int corner_id = -1;
    for (const auto& [id, neighbors] : adj) {
        if (static_cast<int>(neighbors.size()) == 2) {
            corner_id = id;
            break;
        }
    }
    if (corner_id == -1) {
        throw std::runtime_error("No corner found");
    }

    std::unordered_map<int, std::pair<int, int>> coords;
    std::vector<std::vector<int>> pos_to_node(side, std::vector<int>(side, -1));

    bool coords_assigned = false;
    for (int attempt = 0; attempt < 2; ++attempt) {
        if (assign_coords(corner_id, adj, side, num_nodes,
                          coords, pos_to_node, attempt == 0)) {
            coords_assigned = true;
            break;
        }
    }
    if (!coords_assigned) {
        throw std::runtime_error("Failed to assign grid coordinates");
    }

    // Known actual positions from the puzzle
    const int target_light = 2026;
    const std::unordered_map<int, std::pair<int, int>> known_positions = {
        {1, {47, 30}},
        {2, {29, 59}},
        {3, {56, 35}}
    };

    // Verify that lights 1, 2, 3 exist in our grid
    for (const auto& [id, pos] : known_positions) {
        if (coords.find(id) == coords.end()) {
            throw std::runtime_error("Light " + std::to_string(id) + " not found in grid");
        }
    }
    if (coords.find(target_light) == coords.end()) {
        throw std::runtime_error("Light " + std::to_string(target_light) + " not found in grid");
    }

    // Try all 8 symmetries to find which one, combined with an offset,
    // maps the three known lights to their actual positions
    auto transforms = get_transforms();

    for (const auto& t : transforms) {
        auto [r1, c1] = t.apply(coords[1].first, coords[1].second, side);
        auto [r2, c2] = t.apply(coords[2].first, coords[2].second, side);
        auto [r3, c3] = t.apply(coords[3].first, coords[3].second, side);

        // Compute offset from each known light
        int off_r1 = known_positions.at(1).first - r1;
        int off_c1 = known_positions.at(1).second - c1;
        int off_r2 = known_positions.at(2).first - r2;
        int off_c2 = known_positions.at(2).second - c2;
        int off_r3 = known_positions.at(3).first - r3;
        int off_c3 = known_positions.at(3).second - c3;

        // All offsets must be the same
        if (off_r1 != off_r2 || off_c1 != off_c2 ||
            off_r1 != off_r3 || off_c1 != off_c3) {
            continue;
        }

        // This transform works! Apply it to light 2026
        auto [r_target, c_target] = t.apply(
            coords[target_light].first,
            coords[target_light].second,
            side);

        return {r_target + off_r1, c_target + off_c1};
    }

    throw std::runtime_error("No valid transformation found");
}

int main(int argc, char* argv[]) {
    if (argc != 2) {
        std::cerr << "Usage: " << argv[0] << " <input_file>" << std::endl;
        return 1;
    }

    try {
        auto [row, col] = find_light_2026_coords(argv[1]);
        std::cout << row << "," << col << std::endl;
    } catch (const std::exception& e) {
        std::cerr << "Error: " << e.what() << std::endl;
        return 1;
    }

    return 0;
}