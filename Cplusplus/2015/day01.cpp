#include <expected>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <print>
#include <ranges>    // Required for zip and iota
#include <string>
#include <optional>

using FileResult = std::expected<std::string, std::string>;

FileResult read_file_to_string(const std::string& filename) {
    std::ifstream file(filename, std::ios::binary);
    if (!file) {
        return std::unexpected("Could not open file: " + filename);
    }

    auto size = std::filesystem::file_size(filename);
    std::string contents;
    contents.reserve(size);
    contents.assign(std::istreambuf_iterator<char>(file), std::istreambuf_iterator<char>());
    return contents;
}

void solve_day01(const std::string& filename) {
    auto contents_res = read_file_to_string(filename);

    if (!contents_res) {
        std::println(std::cerr, "Error: {}", contents_res.error());
        return;
    }

    const std::string& instructions = *contents_res;
    int floor = 0;
    std::optional<size_t> basement_pos;

    /**
     * C++23 Compatibility for 'enumerate':
     * std::views::iota(1u) generates a sequence: 1, 2, 3, ...
     * std::views::zip pairs that sequence with the characters in instructions.
     * 
     * result: (1, char[0]), (2, char[1]), (3, char[2])...
     */
    for (auto [position, move] : std::views::zip(std::views::iota(1u), instructions)) {
        if (move == '(') {
            floor++;
        } else if (move == ')') {
            floor--;
        }

        if (!basement_pos && floor == -1) {
            basement_pos = position; // position is already 1-based from iota(1u)
        }
    }

    std::println("2015 Day 01 Part 1: {}", floor);
    if (basement_pos) {
        std::println("2015 Day 01 Part 2: {}", *basement_pos);
    }
}

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::println(std::cerr, "Usage: {} <filename>", argv[0]);
        return 1;
    }

    solve_day01(argv[1]);
    return 0;
}
