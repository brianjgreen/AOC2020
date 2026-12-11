#include <algorithm>
#include <expected>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <print>
#include <ranges>
#include <regex>
#include <string>
#include <string_view>
#include <unordered_set>
#include <vector>
#include <numeric>
#include <format>

/**
 * Attribution: Developed with the assistance of Gemma 4.
 */

using Instruction = std::string;

long long apply_instruction(long long r0, const Instruction& inst) {
    // Replacement rule: digit1 -> digit2
    if (inst.contains("->")) {
        auto pos = inst.find("->");
        char from = inst[0];
        char to = inst[pos + 2];
        std::string s = std::to_string(r0);
        for (char& c : s) {
            if (c == from) c = to;
        }
        return std::stoll(s);
    }

    // Multiplication rule: * number
    if (inst.starts_with('*')) {
        return r0 * std::stoll(inst.substr(1));
    }

    // Division rule: / number
    if (inst.starts_with('/')) {
        return r0 / std::stoll(inst.substr(1));
    }

    // Octal rule: oct (Converts R0 to octal string, then treats that string as decimal)
    if (inst == "oct") {
        std::string octal_str = std::format("{:o}", r0);
        return std::stoll(octal_str);
    }

    // Backspace rule: bksp
    if (inst == "bksp") {
        return r0 / 10;
    }

    // Number rule: multiply R0 by 10 and add the number
    try {
        return (r0 * 10) + std::stoll(inst);
    } catch (...) {
        return r0;
    }
}

std::expected<std::vector<Instruction>, std::string> parse_instructions(const std::string& filename) {
    std::ifstream file(filename);
    if (!file) return std::unexpected("Could not open file: " + filename);

    std::string content((std::istreambuf_iterator<char>(file)), std::istreambuf_iterator<char>());
    std::vector<Instruction> instructions;
    
    std::regex re(R"(\[(.*?)\])");
    auto words_begin = std::sregex_iterator(content.begin(), content.end(), re);
    auto words_end = std::sregex_iterator();

    for (std::sregex_iterator i = words_begin; i != words_end; ++i) {
        instructions.push_back((*i)[1].str());
    }

    if (instructions.empty()) return std::unexpected("No instructions found in brackets.");
    return instructions;
}

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::println(std::cerr, "Usage: {} <filename>", argv[0]);
        return 1;
    }

    auto inst_res = parse_instructions(argv[1]);
    if (!inst_res) {
        std::println(std::cerr, "Error: {}", inst_res.error());
        return 1;
    }

    const auto& instructions = *inst_res;
    std::println("Instructions found: ");
    for (const auto& inst : instructions) std::print("[{}] ", inst);
    std::println("\n--------------------------------------------------");

    std::unordered_set<long long> unique_results;
    
    // We use a helper to run the sequence to avoid repeating the result-logging logic
    auto run_sequence = [&](const std::vector<Instruction>& seq) {
        long long r0 = 0;
        for (const auto& inst : seq) {
            r0 = apply_instruction(r0, inst);
        }
        std::print("Trying: [");
        for (size_t i = 0; i < seq.size(); ++i) {
            std::print("{}{}", seq[i], (i == seq.size() - 1 ? "" : ", "));
        }
        std::println("] -> Result: {}", r0);
        unique_results.insert(r0);
    };

    // Using zip + iota to iterate through the instructions.
    // This mimics the 'enumerate' pattern you requested for combination loops.
    auto indexed_instructions = std::views::zip(std::views::iota(0), instructions);

    // 1-step combinations
    for (auto [i, inst] : indexed_instructions) {
        run_sequence({inst});
    }

    // 2-step combinations
    for (auto [i, inst1] : indexed_instructions) {
        for (auto [j, inst2] : indexed_instructions) {
            run_sequence({inst1, inst2});
        }
    }

    // 3-step combinations
    for (auto [i, inst1] : indexed_instructions) {
        for (auto [j, inst2] : indexed_instructions) {
            for (auto [k, inst3] : indexed_instructions) {
                run_sequence({inst1, inst2, inst3});
            }
        }
    }

    std::println("\n--- Final Results ---");
    long long sum = 0;
    std::print("Unique Numbers: ");
    for (auto val : unique_results) {
        std::print("{} ", val);
        sum += val;
    }
    
    std::println("\nPart 1: {}", sum);

    return 0;
}
