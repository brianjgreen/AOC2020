/**
 * Author: Gemma 4 31B Q6
 * 
 * Prompts:
 * - create a typescript file with comments at the top that credit Gemma 4 31B Q6 as
 *   the code author. place all prompts from this chat in a list in the comments 
 *   near the top. I will use tsx to execute the typescript file. Read a text file. 
 *   each line of the text file is a number a dash and one or more numbers separated 
 *   by commas, Create a dictionary where the key is a number and value is a list of 
 *   unique values. Create a key for the number before the dash, if the key already 
 *   exists, append the numbers after the dash into the value list, no duplicate 
 *   numbers, then for each of the numbers after the dash, create keys for those 
 *   values and their values are a list with the number before the dash or appended 
 *   to their list, no duplicates in the list, show the top 3 keys with the largest 
 *   number of values in their list, word wrap the prompt comment to match the code 
 *   width
 * - the text filename is a command lone parameter
 * - can you make me a diagram of the connections between the keys using the the 
 *   list of values
 * - have the code generate a mermaid diagram
 * - can you update the code to geneate an html file that when openmed by a web 
 *   browser it shows the mermaid diagram, do not print the top 3 and do not print 
 *   thr mermaid code
 * - Syntax error in text mermaid version 12.4.1 Edge limit exceeded. 500 edges 
 *   found, but the limit is 500. Initialize mermaid with maxEdges set to a higher 
 *   number to allow more edges. You cannot set this config via configuration 
 *   inside the diagram as it is a secure config. You have to call mermaid.initialize.
 * - remove the mermaid diagram generation, remove the html generation, are you 
 *   able to take each key and traverse all connected keys, watch out for infinite 
 *   loops with the bidirectional nature of the connections, maybe keep track of 
 *   those keys already traversed, then print the key or keys where their biggest 
 *   number of hops to any other key is the fewest number of hops that any other 
 *   key's longest number of hops.
 */

import * as fs from 'fs';
import * as path from 'path';

/**
 * Finds the "center" of the graph.
 * The center consists of nodes with the minimum eccentricity.
 * Eccentricity is the maximum distance from a node to any other reachable node.
 */
function findGraphCenter(filePath: string): void {
    try {
        const data = fs.readFileSync(filePath, 'utf8');
        const lines = data.split(/\r?\n/);
        
        const adjList = new Map<number, Set<number>>();

        const addRelation = (key: number, value: number) => {
            if (!adjList.has(key)) adjList.set(key, new Set());
            adjList.get(key)!.add(value);
        };

        // Build the graph
        for (const line of lines) {
            if (!line.trim()) continue;
            const [leftPart, rightPart] = line.split('-');
            if (!leftPart || !rightPart) continue;

            const leftNum = parseInt(leftPart.trim(), 10);
            const rightNums = rightPart.split(',').map(n => parseInt(n.trim(), 10));
            if (isNaN(leftNum)) continue;

            for (const rightNum of rightNums) {
                if (isNaN(rightNum)) continue;
                addRelation(leftNum, rightNum);
                addRelation(rightNum, leftNum);
            }
        }

        const allNodes = Array.from(adjList.keys());
        if (allNodes.length === 0) {
            console.log("No valid data found in file.");
            return;
        }

        // Map to store the maximum distance (eccentricity) for each node
        const eccentricities = new Map<number, number>();

        for (const startNode of allNodes) {
            let maxDist = 0;
            const distances = new Map<number, number>();
            const queue: number[] = [startNode];
            
            distances.set(startNode, 0);

            // Breadth-First Search (BFS) to find distances to all reachable nodes
            let head = 0;
            while (head < queue.length) {
                const curr = queue[head++];
                const dist = distances.get(curr)!;

                if (dist > maxDist) maxDist = dist;

                const neighbors = adjList.get(curr);
                if (neighbors) {
                    for (const neighbor of neighbors) {
                        if (!distances.has(neighbor)) {
                            distances.set(neighbor, dist + 1);
                            queue.push(neighbor);
                        }
                    }
                }
            }
            eccentricities.set(startNode, maxDist);
        }

        // Find the minimum eccentricity value
        let minEccentricity = Infinity;
        for (const ecc of eccentricities.values()) {
            if (ecc < minEccentricity) minEccentricity = ecc;
        }

        // Find all nodes that have this minimum eccentricity
        const centerNodes: number[] = [];
        for (const [node, ecc] of eccentricities.entries()) {
            if (ecc === minEccentricity) {
                centerNodes.push(node);
            }
        }

        console.log(`Minimum maximum distance found: ${minEccentricity}`);
        console.log(`Key(s) with this distance: ${centerNodes.join(', ')}`);

    } catch (error) {
        if ((error as any).code === 'ENOENT') {
            console.error(`Error: The file '${filePath}' was not found.`);
        } else {
            console.error("An error occurred:", error);
        }
    }
}

function main() {
    const filePath = process.argv[2];
    if (!filePath) {
        console.log("Usage: npx tsx <filename.ts> <path-to-text-file>");
        process.exit(1);
    }
    findGraphCenter(path.resolve(filePath));
}

main();
