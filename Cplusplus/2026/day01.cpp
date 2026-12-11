#include <algorithm>
#include <expected>
#include <filesystem>
#include <fstream>
#include <iostream> 
#include <print>     
#include <ranges>
#include <string>
#include <unordered_map>
#include <vector>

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

    std::vector<std::pair<long long, int>> sortedNumbers;
    sortedNumbers.reserve(frequencyMap.size());
    for (const auto& [val, count] : frequencyMap) {
        sortedNumbers.emplace_back(val, count);
    }

    std::ranges::sort(sortedNumbers, std::ranges::greater{}, &std::pair<long long, int>::second);

    // Part 1: Top 3 
    // Using zip + iota to mimic enumerate
    long long part1Result = 1;
    for (auto [i, pair] : std::views::zip(std::views::iota(0), sortedNumbers | std::views::take(3))) {
        part1Result *= pair.first;
    }

    // Part 2: Bottom 3
    // Using zip + iota + reverse to mimic enumerate on the end of the list
    long long part2Result = 1;
    for (auto [i, pair] : std::views::zip(std::views::iota(0), sortedNumbers | std::views::reverse | std::views::take(3))) {
        part2Result *= pair.first;
    }

    std::println("part 1: {}", part1Result);
    std::println("part 2: {}", part2Result);

    return 0;
}
