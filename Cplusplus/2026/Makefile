# Compiler
CXX = g++

# Compiler flags
# -std=c++23: Enables C++23 features
# -O3: High optimization for performance
# -Wall: Enable all common warnings
CXXFLAGS = -std=c++23 -O3 -Wall

# 1. Find all files that match the pattern day*.cpp
SRCS = $(wildcard day*.cpp)

# 2. Generate a list of target binaries by removing the .cpp extension
# Example: day01.cpp becomes day01
BINS = $(SRCS:.cpp=)

# Default target: build all binaries
all: $(BINS)

# Pattern rule: How to build a binary from a .cpp file
# $@ refers to the target (the binary name)
# $< refers to the first prerequisite (the .cpp file)
%: %.cpp
	$(CXX) $(CXXFLAGS) $< -o $@

# Clean target: removes all generated binaries
clean:
	rm -f $(BINS)

# .PHONY ensures that 'all' and 'clean' aren't confused with actual files
.PHONY: all clean
