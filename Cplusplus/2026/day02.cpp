#include <algorithm>
#include <expected>
#include <fstream>
#include <iostream>
#include <print>
#include <string>
#include <string_view>
#include <unordered_map>
#include <vector>

/**
 * Attribution: Developed with the assistance of Gemma 4.
 */

/**
 * Calculates total distance based on the "roygbv" spectrum.
 * If the distance is 0 or negative, it wraps around the 6-character circle.
 */
long long calculate_distance(std::string_view instructions) {
    const std::string_view reference = "roygbv";
    long long total_distance = 0;
    char current_char = 'r'; // Always start at 'r'

    for (char next_char : instructions) {
        // Find indices in the reference string
        int start_idx = static_cast<int>(reference.find(current_char));
        int finish_idx = static_cast<int>(reference.find(next_char));

        if (start_idx == -1 || finish_idx == -1) continue;

        int diff = finish_idx - start_idx;
        
        // The TypeScript logic: if diff <= 0, add 6 to wrap around the circle
        if (diff <= 0) {
            diff += 6;
        }
        
        total_distance += diff;
        current_char = next_char;
    }
    return total_distance;
}

// Helper to read file into string with error handling
std::expected<std::string, std::string> read_file(const std::string& filename) {
    std::ifstream file(filename);
    if (!file) return std::unexpected("Could not open file: " + filename);
    
    // Read entire file into string
    return std::string((std::istreambuf_iterator<char>(file)), std::istreambuf_iterator<char>());
}

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::println(std::cerr, "Usage: {} <filename>", argv[0]);
        return 1;
    }

    auto file_res = read_file(argv[1]);
    if (!file_res) {
        std::println(std::cerr, "Error: {}", file_res.error());
        return 1;
    }

    // Remove trailing whitespace/newlines to match TS .trim()
    std::string input = *file_res;
    while (!input.empty() && std::isspace(input.back())) {
        input.pop_back();
    }

    // --- Part 1 ---
    std::println("part 1: {}", calculate_distance(input));

    // --- Part 2 ---
    // To maximize distance, we group characters in the order: r -> v -> b -> g -> y -> o
    const std::string_view optimal_order = "rvbgyo";
    std::unordered_map<char, int> counts;
    for (char c : input) {
        counts[c]++;
    }

    std::string rearranged;
    rearranged.reserve(input.size());
    for (char color : optimal_order) {
        if (counts.contains(color)) {
            rearranged.append(counts[color], color);
        }
    }

    std::println("part 2: {}", calculate_distance(rearranged));

    return 0;
}
