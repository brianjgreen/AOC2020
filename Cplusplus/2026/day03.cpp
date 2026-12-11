#include <algorithm>
#include <expected>
#include <fstream>
#include <iostream>
#include <print>
#include <ranges>
#include <string>
#include <vector>

/**
 * Attribution: Developed with the assistance of Gemma 4.
 */

struct Point {
    int x, y;
};

// Helper to read file into a vector of strings (the grid)
std::expected<std::vector<std::string>, std::string> read_grid(const std::string& filename) {
    std::ifstream file(filename);
    if (!file) return std::unexpected("Could not open file: " + filename);

    std::vector<std::string> grid;
    std::string line;
    while (std::getline(file, line)) {
        if (!line.empty()) {
            grid.push_back(line);
        }
    }
    return grid;
}

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::println(std::cerr, "Usage: {} <filename>", argv[0]);
        return 1;
    }

    auto grid_res = read_grid(argv[1]);
    if (!grid_res) {
        std::println(std::cerr, "Error: {}", grid_res.error());
        return 1;
    }

    const auto& grid = *grid_res;
    if (grid.empty()) return 0;

    int max_lines = static_cast<int>(grid.size());
    int max_chars = 0;
    std::vector<Point> hash_points;

    // Process grid: store only the coordinates of '#' for efficient iteration
    for (int y = 0; y < max_lines; ++y) {
        if (static_cast<int>(grid[y].size()) > max_chars) {
            max_chars = static_cast<int>(grid[y].size());
        }
        for (int x = 0; x < static_cast<int>(grid[y].size()); ++x) {
            if (grid[y][x] == '#') {
                hash_points.push_back({x, y});
            }
        }
    }

    int counter = 0;
    int limit = std::max(max_chars, max_lines);

    // Use zip + iota to iterate i from 1 up to limit
    // We use iota(1) and take(limit) to get the range [1, limit]
    for (auto [i, _] : std::views::zip(std::views::iota(1), std::views::iota(0) | std::views::take(limit))) {
        
        // For every '#' point, check if it's the top-left corner of a square of size i
        for (const auto& [x, y] : hash_points) {
            int right = x + i;
            int bottom = y + i;

            // Bounds check: ensure the other corners are within the grid dimensions
            if (bottom < max_lines && right < static_cast<int>(grid[y].size())) {
                // Check for the existence of the other three corners of the square
                if (grid[y][right] == '#' && 
                    grid[bottom][x] == '#' && 
                    grid[bottom][right] == '#') {
                    counter++;
                }
            }
        }
    }

    std::println("part 1: {}", counter);

    return 0;
}
