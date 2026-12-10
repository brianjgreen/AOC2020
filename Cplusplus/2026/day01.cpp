#include <algorithm>
#include <expected>
#include <filesystem>
#include <fstream>
#include <iostream> // Required for std::cerr
#include <print>     // Required for std::println
#include <ranges>
#include <string>
#include <unordered_map>
#include <vector>

// Use a type alias for clarity
using FreqMap = std::unordered_map<long long, int>;
using FileResult = std::expected<FreqMap, std::string>;

FileResult read_frequencies(const std::string& filename) {
    std::ifstream file(filename);
    if (!file) {
        return std::unexpected("Could not open file: " + filename);
    }

    FreqMap counts;
    long long num;
    while (file >> num) {
        counts[num]++;
    }
    return counts;
}

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::println(std::cerr, "Usage: {} <filename>", argv[0]);
        return 1;
    }

    auto result = read_frequencies(argv[1]);

    if (!result) {
        std::println(std::cerr, "Error: {}", result.error());
        return 1;
    }

    const auto& frequencyMap = *result;

    if (frequencyMap.size() < 3) {
        std::println(std::cerr, "Error: File must contain at least 3 unique numbers.");
        return 1;
    }

    // FIX: We manually create the vector without 'const' in the pair.
    // This allows std::ranges::sort to actually move the elements.
    std::vector<std::pair<long long, int>> sortedNumbers;
    sortedNumbers.reserve(frequencyMap.size());
    for (const auto& [val, count] : frequencyMap) {
        sortedNumbers.emplace_back(val, count);
    }

    // Sort by frequency in descending order using a projection.
    std::ranges::sort(sortedNumbers, std::ranges::greater{}, &std::pair<long long, int>::second);

    // Part 1: Top 3
    long long part1Result = 1;
    for (int i = 0; i < 3; ++i) {
        part1Result *= sortedNumbers[i].first;
    }

    // Part 2: Bottom 3
    long long part2Result = 1;
    int n = sortedNumbers.size();
    for (int i = n - 1; i >= n - 3; --i) {
        part2Result *= sortedNumbers[i].first;
    }

    std::println("part 1: {}", part1Result);
    std::println("part 2: {}", part2Result);

    return 0;
}
