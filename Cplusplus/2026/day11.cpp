#include <iostream>
#include <fstream>
#include <string>
#include <string_view>
#include <charconv> // std::from_chars
#include <print>    // C++23 std::print
#include <cctype>   // std::isspace

/**
 * Fast 64-bit integer parsing using std::from_chars.
 * Handles positive and negative numbers.
 */
long long fast_stoll(std::string_view sv) {
    long long value = 0;
    // Trim leading spaces so std::from_chars starts exactly at the sign or digit
    while (!sv.empty() && std::isspace(static_cast<unsigned char>(sv.front()))) {
        sv.remove_prefix(1);
    }
    
    // Parse the number into the 64-bit long long variable
    std::from_chars(sv.data(), sv.data() + sv.size(), value);
    return value;
}

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::println("Usage: {} <filename>", argv[0]);
        return 1;
    }

    std::ifstream file(argv[1]);
    if (!file.is_open()) {
        std::println(std::cerr, "Error: Could not open file {}", argv[1]);
        return 1;
    }

    // Initial value as 64-bit signed integer
    long long acc = 2026;
    std::string line;

    while (std::getline(file, line)) {
        if (line.empty()) continue;

        std::string_view sv(line);
        
        // 1. Split the line into the instruction and the optional condition
        std::string_view instruction;
        std::string_view condition;
        
        if (auto if_pos = sv.find(" if "); if_pos != std::string_view::npos) {
            instruction = sv.substr(0, if_pos);
            condition = sv.substr(if_pos + 4); // Skip " if "
        } else {
            instruction = sv;
        }

        // 2. Evaluate condition if it exists
        if (!condition.empty()) {
            bool condition_met = false;
            if (auto lt_pos = condition.find('<'); lt_pos != std::string_view::npos) {
                long long Y = fast_stoll(condition.substr(lt_pos + 1));
                if (acc < Y) condition_met = true;
            } else if (auto gt_pos = condition.find('>'); gt_pos != std::string_view::npos) {
                long long Y = fast_stoll(condition.substr(gt_pos + 1));
                if (acc > Y) condition_met = true;
            }
            
            if (!condition_met) continue; // Skip instruction if condition is false
        }

        // 3. Process instruction
        // We check for '+' first to identify "acc = acc + X"
        if (auto plus_pos = instruction.find('+'); plus_pos != std::string_view::npos) {
            long long X = fast_stoll(instruction.substr(plus_pos + 1));
            acc += X;
        } 
        // Otherwise, identify "acc = X - acc"
        else if (auto eq_pos = instruction.find('='); eq_pos != std::string_view::npos) {
            // We search for the minus sign that acts as the operator.
            // Since the format is "acc = X - acc", the operator is the LAST minus sign.
            if (auto minus_pos = instruction.rfind('-'); minus_pos != std::string_view::npos) {
                // X is the part between the '=' and the operator '-'
                std::string_view x_part = instruction.substr(eq_pos + 1, minus_pos - (eq_pos + 1));
                long long X = fast_stoll(x_part);
                acc = X - acc;
            }
        }
    }

    std::println("Part 1: {}", acc);

    return 0;
}
