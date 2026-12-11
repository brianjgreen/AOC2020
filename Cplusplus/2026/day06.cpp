#include <algorithm>
#include <expected>
#include <fstream>
#include <iostream>
#include <print>
#include <ranges>
#include <string>
#include <string_view>
#include <unordered_map>
#include <unordered_set>
#include <vector>
#include <queue>
#include <sstream>

/**
 * Attribution: Developed with the assistance of Gemma 4.
 */

using AdjacencyList = std::unordered_map<int, std::vector<int>>;

// Helper to trim whitespace from string_view
std::string_view trim(std::string_view sv) {
    auto start = sv.find_first_not_of(" \t\n\r");
    if (start == std::string_view::npos) return "";
    auto end = sv.find_last_not_of(" \t\n\r");
    return sv.substr(start, end - start + 1);
}

// Parses the file into an undirected graph
std::expected<AdjacencyList, std::string> build_graph(const std::string& filename) {
    std::ifstream file(filename);
    if (!file) return std::unexpected("Could not open file: " + filename);

    AdjacencyList adj;
    std::string line;
    while (std::getline(file, line)) {
        if (line.empty()) continue;

        auto dash_pos = line.find('-');
        if (dash_pos == std::string::npos) continue;

        try {
            int left_num = std::stoi(std::string(trim(line.substr(0, dash_pos))));
            std::string right_part = line.substr(dash_pos + 1);
            
            // Split right part by commas
            for (auto part : std::views::split(right_part, ',')) {
                auto trimmed_part = trim(std::string_view(part.begin(), part.end()));
                if (trimmed_part.empty()) continue;
                
                int right_num = std::stoi(std::string(trimmed_part));
                
                // Bidirectional relationship
                adj[left_num].push_back(right_num);
                adj[right_num].push_back(left_num);
            }
        } catch (...) {
            continue; // Skip malformed lines
        }
    }

    // Remove duplicates from adjacency lists to ensure correctness
    for (auto& [node, neighbors] : adj) {
        std::ranges::sort(neighbors);
        auto [first, last] = std::ranges::unique(neighbors);
        neighbors.erase(first, last);
    }

    return adj;
}

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::println(std::cerr, "Usage: {} <filename>", argv[0]);
        return 1;
    }

    auto graph_res = build_graph(argv[1]);
    if (!graph_res) {
        std::println(std::cerr, "Error: {}", graph_res.error());
        return 1;
    }

    const auto& adj = *graph_res;
    if (adj.empty()) {
        std::println("No valid data found in file.");
        return 0;
    }

    // Convert map keys to vector for indexing
    std::vector<int> all_nodes;
    all_nodes.reserve(adj.size());
    for (const auto& [node, _] : adj) {
        all_nodes.push_back(node);
    }

    std::unordered_map<int, int> eccentricities;
    int min_eccentricity = std::numeric_limits<int>::max();

    // Use zip + iota to mimic enumerate while calculating eccentricity for every node
    for (auto [i, start_node] : std::views::zip(std::views::iota(0), all_nodes)) {
        int max_dist = 0;
        std::unordered_map<int, int> distances;
        std::queue<int> q;

        distances[start_node] = 0;
        q.push(start_node);

        while (!q.empty()) {
            int curr = q.front();
            q.pop();

            int dist = distances[curr];
            max_dist = std::max(max_dist, dist);

            if (adj.contains(curr)) {
                for (int neighbor : adj.at(curr)) {
                    if (!distances.contains(neighbor)) {
                        distances[neighbor] = dist + 1;
                        q.push(neighbor);
                    }
                }
            }
        }
        
        eccentricities[start_node] = max_dist;
        min_eccentricity = std::min(min_eccentricity, max_dist);
    }

    // Find all nodes that match the minimum eccentricity
    std::vector<int> center_nodes;
    for (const auto& [node, ecc] : eccentricities) {
        if (ecc == min_eccentricity) {
            center_nodes.push_back(node);
        }
    }
    
    std::ranges::sort(center_nodes);

    std::println("Minimum maximum distance found: {}", min_eccentricity);
    std::print("Key(s) with this distance: ");
    for (size_t i = 0; i < center_nodes.size(); ++i) {
        std::print("{}{}", center_nodes[i], (i == center_nodes.size() - 1 ? "" : ", "));
    }
    std::println("");

    return 0;
}
