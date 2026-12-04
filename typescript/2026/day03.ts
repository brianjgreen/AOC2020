/**
 * Author: Gemma 4 31B Q6
 * 
 * Prompts:
 * - "create a typescript file with comments at the top that credit Gemma 4 31B Q6 as the code author. place all prompts from this chat in a list in the comments near the top. I will use tsx to execute the typescript file. Read a text file. it will be lines of "." and "#" characters. Create a dictionary. Every time you read an # char, create a key x,y where x is the position of the char in the line and y is the line number. The value is 1. Keep track of the max num of characters in a line and the max number of lines. After reading the text file, Create a counter. Create a loop from i to the greater of max num of chars in a line or the max number of lines. run the loop for every key. if there are keys for x,y and x+i,y and x,y+i and x+i,x+i, increment the counter. show the counter and label that part 1"
 * - "the test filename should be a parameter"
 */

import * as fs from 'fs';

function solve() {
    // Get the filename from the command line arguments
    // process.argv[0] is the node path, process.argv[1] is the script path
    const fileName = process.argv[2];
    
    if (!fileName) {
        console.error("Error: Please provide a filename as a parameter. Example: tsx script.ts input.txt");
        process.exit(1);
    }
    
    if (!fs.existsSync(fileName)) {
        console.error(`Error: File '${fileName}' not found.`);
        process.exit(1);
    }

    const content = fs.readFileSync(fileName, 'utf-8');
    const lines = content.split(/\r?\n/);
    
    // Dictionary to store # positions: key is "x,y", value is 1
    const points: Record<string, number> = {};
    let maxChars = 0;
    const maxLines = lines.length;

    // Process the file
    for (let y = 0; y < lines.length; y++) {
        const line = lines[y];
        if (line.length > maxChars) {
            maxChars = line.length;
        }

        for (let x = 0; x < line.length; x++) {
            if (line[x] === '#') {
                points[`${x},${y}`] = 1;
            }
        }
    }

    let counter = 0;
    const limit = Math.max(maxChars, maxLines);
    
    // Get all keys that were marked as #
    const keys = Object.keys(points);

    // Loop from i = 1 up to the greater of max width or max height
    for (let i = 1; i <= limit; i++) {
        for (const key of keys) {
            const [x, y] = key.split(',').map(Number);

            // Check for the existence of the other three corners of the square
            const right = `${x + i},${y}`;
            const bottom = `${x},${y + i}`;
            const bottomRight = `${x + i},${y + i}`;

            if (
                points[right] === 1 && 
                points[bottom] === 1 && 
                points[bottomRight] === 1
            ) {
                counter++;
            }
        }
    }

    console.log(`part 1: ${counter}`);
}

solve();
