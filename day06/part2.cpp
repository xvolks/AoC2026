#include <cassert>
#include <charconv>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <map>
#include <set>
#include <sstream>
#include <string>
#include <system_error>

using namespace::std;

struct Util {
public:
  static vector<string> split(const string& text, char delimiter) {
    vector<string> parts;
    istringstream stream(text);
    string part;

    while (getline(stream, part, delimiter)) {
      parts.push_back(part);
    }

    return parts;
  }


  static bool parse_int(const string& text, int& value) {
    const char* begin = text.data();
    const char* end = begin + text.size();

    auto [ptr, ec] = from_chars(begin, end, value);

    return ec == errc{} && ptr == end;
  }

  static bool parse_ints(const vector<string>& i_str, vector<int>& ints) {
    for (const string& s : i_str) {
      int value = -1;
      if (! parse_int(s, value)) {
        cerr << "Failed to parse int: " << s << endl;
        return false;
      }
      ints.push_back(value);
    }
    return true;
  }

  static
  std::set<int> intersection(std::vector<int> a, std::vector<int> b) {
    std::sort(a.begin(), a.end());
    std::sort(b.begin(), b.end());

    std::vector<int> result;
    std::set_intersection(
                          a.begin(), a.end(),
                          b.begin(), b.end(),
                          std::back_inserter(result)
                         );
    return std::set<int>(result.begin(), result.end());
  }
};


struct Square {

  vector<int> corners {-1, -1, -1, -1};

  bool is_present(int a, int& pos) {
    for (int i=0; i<4; ++i) {
      if (corners[i] == a) {
        pos = i;
        return true;
      }
    }
    pos = -1;
    return false;
  }

  bool fill_corners(int a, int b) {
    if (corners[0] == -1) {
      corners[0] = a;
      corners[1] = b;
      return false;
    }
    int pos_a, pos_b;
    bool has_a = is_present(a, pos_a);
    bool has_b = is_present(b, pos_b);
    if (has_a && has_b) return false;
    if (has_a) {
      corners[pos_a+1] = b;
    } else if (has_b) {
      corners[pos_b+1] = a;
    } else {
      corners[2] = a;
      corners[3] = b;
    }

    return corners[3] != -1;
  }

  string to_string() const {
    string s = "" + std::to_string(corners[0]);
    for (int i=1; i<4; ++i) {
      s += ", " + std::to_string(corners[i]);
    }
    return s;
  }
};


struct Part2 {
  map<int, set<int>> lights;

  bool load_puzzle(const string filename, vector<string>& puzzle) {
    ifstream file(filename);

    if (! file) {
      cerr << "Failed to read puzzle @ " + filename << endl;
      return false;

    }

    string line;
    while (getline(file, line)) {
      puzzle.push_back(line);
    }

    return true;
  }

  bool parse_puzzle(vector<string> puzzle_text) {
    for (string& line : puzzle_text) {
      vector<string> light_connected = Util::split(line, '-');
      assert(light_connected.size() == 2);
      string from = light_connected[0];
      string to = light_connected[1];
      vector<string> tos = Util::split(to, ',');
      vector<int> i_tos;
      if (! Util::parse_ints(tos, i_tos)) {
        return false;
      }
      int i_from = -1;
      if (! Util::parse_int(from, i_from)) {
        cerr << "Failed to parse from: " << from << endl;
        return false;
      }
      // cout << i_from << " is connected to at least " << i_tos[0] << endl;
      set<int> tos_set(i_tos.begin(), i_tos.end());
      this->lights[i_from] = tos_set;
    }

    return true;
  }

  bool reconstruct_missing_connections() {
    map<int, set<int>> new_from;
    // Here we seek for lights that are not stored as keys
    for (const auto& [from, tos] : this->lights) {
      for (const auto& to : tos) {
        if (this->lights.find(to) == this->lights.end()) {
          // this one was not found, add it
          if (new_from.find(to) == new_from.end()) {
            new_from[to] = set<int>();
          }
          new_from[to].emplace(from);
        }
      }
    }
    this->lights.insert(new_from.begin(), new_from.end());

    // Now we should have all keys set
    new_from.clear();
    map<int, set<int>> missing_to;
    for (const auto& [from, tos] : this->lights) {
      for (const auto& to : tos) {
        auto& v = this->lights[to];
        if (v.find(from) == v.end()) {
          // this is missing, add it
          if (missing_to.find(to) == missing_to.end()) {
            missing_to[to] = set<int>();
          }
          missing_to[to].emplace(from);
        }
      }
    }

    // add the missing ones to the main map
    for (const auto& [from, tos] : missing_to) {
      for (const auto& to : tos) {
        this->lights[from].emplace(to);
      }
    }

    side_size();
    return true;
  }

  /** corners are the only lights that have 2 connections */
  bool find_corners(set<int>& corners) {
    for (const auto& [key, value] : this->lights) {
      if (value.size() == 2) {
        corners.emplace(key);
      }
    }

    if (corners.size() != 4) {
      cerr << "Found " << corners.size() << ", expected 4!" << endl;
      return false;
    }
    return true;
  }


  bool find_next(int current, int& next, int& step, const vector<int>& targets, set<int>& visited, bool follow_borders, vector<int>* path) {
    if (step-- <= 0) {
      cout << "----------- no step left ----------" << endl;
      return false;
    // } else {
    //   cout << current << " -> "<< step << ",";
    }
    auto& starts = this->lights[current];
    for (const int& s : starts) {
      if (find(targets.begin(), targets.end(), s) != targets.end()) {
        next = s;
        return true;
      } else {
        // cout << s << " is not in targets!" << endl;
      }
      if (follow_borders) {
        // only interested in 3 or less connected lights
        if (this->lights[s].size() >= 4) {
          continue;
        }
      }
      if (visited.find(s) == visited.end()) {
        // cout << "Visiting " << s << endl;
        visited.emplace(s);
      } else {
        continue;
      }

      int local_step = step;
      if (find_next(s, next, step, targets, visited, follow_borders, path)) {
        if (path) {
          path->push_back(s);
        }
        return true;
      }
      step = local_step;
    }
    return false;
  }

  // Find a way from c to one other corner in exactly this->side steps
  bool find_opposite_corner(set<int>&corners, const int c, int& op, vector<int>* path, set<int>& visited) {
    auto steps = this->side_size();
    auto targets = vector<int>();
    for (auto& cc : corners) {
      if (cc != c) {
        targets.push_back(cc);
      }
    }
    if (find_next(c, op, steps, targets, visited, true, path)) {
      return true;
    }
    return false;
  }

  int side_size() {
    if (this->side < 0) {
      this->side = sqrt(this->lights.size());
    }
    return this->side;
  }

  bool build_grid(const Square& corners, vector<int>& grid) {
    grid.resize(this->side_size() * this->side_size());
    grid[0] = corners.corners[0];

    set<int> visited = { corners.corners[0] };
    set<int> corn = { corners.corners[0], corners.corners[1] };
    int op = -1;
    vector<int> path = {};
    if (! find_opposite_corner(corn, corners.corners[0], op, &path, visited)) {
      cerr << "failed to find opposite corner!?" << endl;
      return false;
    }
    int i=0;
    int start = -1;
    for (auto it = path.rbegin(); it != path.rend(); ++it) {
      const auto& p = *it;
      if (start == -1) {
        start = p;
      }
      grid[++i] = p;
    }
    grid[++i] = op;

    // First node to avoid!
    visited = { corners.corners[0], start };
    corn = { corners.corners[2], corners.corners[3] };
    path.clear();
    if (! find_opposite_corner(corn, corners.corners[0], op, &path, visited)) {
      cerr << "failed to find opposite corner!?" << endl;
      return false;
    }

    i=0;
    start = -1;
    // Given how it's build, the path is in reverse order!
    for (auto it = path.rbegin(); it != path.rend(); ++it) {
      const auto& p = *it;
      if (start == -1) {
        start = p;
      }
      i += this->side_size();
      grid[i] = p;
    }
    i += this->side_size();
    grid[i] = op;

    for (int y=1; y<this->side_size(); ++y) {
      for (int x=1; x<this->side_size(); ++x) {
        // cout << "Consider value at " << x << ", " << y << endl;
        int left = node_at(grid, x-1, y);
        vector<int> fn_left = free_nodes(grid, x-1, y, left, false);
        int top  = node_at(grid, x, y-1);
        vector<int> fn_top = free_nodes(grid, x, y-1, top, true);
        set<int> intersection = Util::intersection(fn_left, fn_top);
        if (intersection.empty()) {
          cout << "\tEmpty: this is a bug!" << endl;
        }
        if (intersection.size() == 1) {
          node_at(grid, x, y, *intersection.begin());
        }
      }

    }

    return true;
  }

  /**
   * Get node value at x, y
   */
  int node_at(const vector<int>& grid, int x, int y) {
    if (y < 0 || y > side-1 || x < 0 || x > side-1) return -1;
    return grid[y*side + x];
  }

private:
  int side = -1;

  /** Set node value at x, y */
  void node_at(vector<int>& grid, int x, int y, int value) {
    grid[y*side + x] = value;
  }


  /**
   * Search nodes adjacent to the one at x, y
   */
  vector<int>
  free_nodes(const vector<int>& grid, int x, int y, int other, bool is_top) {
    set<int> others = this->lights[other];
    vector<int> ret = {};
    for (auto& i : others) {
      if (is_top) {
        if (i != node_at(grid, x-1, y)
            && i != node_at(grid, x+1, y)) {
          ret.push_back(i);
        }
      } else {
        if (i != node_at(grid, x, y-1)
            && i != node_at(grid, x, y+1)) {
          ret.push_back(i);
        }
      }
    }
    return ret;
  }
};

int main(int argc, char** argv) {
  cout << "Hello, World!" << endl;
  Part2 p2;

  if (argc < 2) {
    cout << "Usage: " << argv[0] << "<puzzle.txt>" << endl;
    return 1;
  }
  vector<string> puzzle_text;
  if (! p2.load_puzzle(argv[1], puzzle_text)) {
    return 2;
  }

  if (! p2.parse_puzzle(puzzle_text)) {
    return 3;
  }
  cout << endl;

  if (! p2.reconstruct_missing_connections()) {
    return 4;
  }

  set<int> corners;
  if (! p2.find_corners(corners)) {
    return 5;
  }

  cout << "Grid is a square of side " << p2.side_size() << " lights "<< endl;

  cout << "Corners: ";
  bool start = true;
  for (int c : corners) {
    if (start) {
      start = false;
      cout << c;
    } else {
      cout << ", " << c;
    }
  }
  cout << endl;

  Square square;
  set<int> visited = {};
  for (int c : corners) {
    visited.emplace(c);
    int op = -1;
    if (! p2.find_opposite_corner(corners, c, op, nullptr, visited)) {
      cout << "Not found for corner " << c << endl;
      return 6;
    }
    square.fill_corners(c, op);
    visited.emplace(op);
    // cout << "Corner: " << c << ", opposite: " << op << endl;
  }

  vector<int> grid;
  p2.build_grid(square, grid);

  // Print the grid
  int i=0;
  for (auto& node : grid) {
    i++;
    cout << std::setw(5) << node;
    if (i % p2.side_size() == 0) {
      cout << endl;
    }
  }

  i = 0;
  int xa=-1, ya=1;
  int xb=-1, yb=1;
  int xc=-1, yc=1;
  int state = 0;
  for (int& node : grid) {
    if (node == 1) {
      xa = i % p2.side_size();
      ya = i / p2.side_size();
      state++;
    } else if (node == 2) {
      xb = i % p2.side_size();
      yb = i / p2.side_size();
      state++;
    } else if (node == 3) {
      xc = i % p2.side_size();
      yc = i / p2.side_size();
      state++;
    }
    if (state == 3) break;
    i++;
  }

  int xad=47, yad=30;
  int xbd=29, ybd=59;
  int xcd=56, ycd=35;

  // Manage test case
  if (p2.side_size() == 3) {
    xad=11; yad=20;
    xbd=10; ybd=22;
    xcd=12; ycd=20;
  }

  // Compute the scale/rot/translate matrix
  // We expect to shear.. hopefully
  //  _        _
  // |m11 m12 tx|
  // |m21 m22 ty|
  // | 0   0   1|
  //  -      -
  //
  // So :
  // x'= m11.x + m12.y + tx
  // y'= m21.x + m22.y + ty
  //
  // m11=(m12.y + tx - x')/x, if x=0 -> m12 = (tx-x')/y
  //

  cout << "A: " << xa << ", " << ya << endl;
  cout << "B: " << xb << ", " << yb << endl;
  cout << "C: " << xc << ", " << yc << endl;

  cout << "A': " << xad << ", " << yad << endl;
  cout << "B': " << xbd << ", " << ybd << endl;
  cout << "C': " << xcd << ", " << ycd << endl;

  // ??? I'm loosing myself
  int Ax = xa + xad;
  int Bx = xb + xbd;
  int Cx = xc + xcd;
  int Ay = ya + yad;
  int By = yb + ybd;
  int Cy = yc + ycd;

  cout << "sA: " << Ax << ", " << Ay << endl;
  cout << "sB: " << Bx << ", " << By << endl;
  cout << "sC: " << Cx << ", " << Cy << endl;




  return 0;
}
