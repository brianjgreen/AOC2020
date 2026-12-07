/**
 * Author: Gemma 4 31B Q6
 * 
 * Prompts:
 * create a typescript file with comments at the top that credit Gemma 4 31B Q6 
 * as the code author. place all prompts from this chat in a list in the comments 
 * near the top. I will use tsx to execute the typescript file. Read a text file. 
 * the filename of the text file is passed from the command line, word wrap the 
 * prompt comment to match the code width, the text is one line with instructions 
 * inside brackets, the instructions are delimited by a space. Make a variable R0 
 * which represents a cpu-like register , create a list of numbers which must only 
 * contain unique values, try all combinations of the instructions in 1 step, 2 
 * steps, and 3 steps, instructions may be used multiple times for the 2 and 3 
 * step combinations, each combination attempt starts with the R0 = 0. after each 
 * combination attempt, place the value in R0 into the list if that number is not 
 * already in the list then set R0 to 0. Instruction that is just a number inside 
 * the brackets means multiply R0 by 10 and add that number, if ihe instruction 
 * is * and a number, multiply R0 by that number, if it is / and a number, divide 
 * R0 by the number rounding down, R0 is an integer, if the instruction is 2 
 * numbers separated by -> then take each digit in R0 that matches the first digit 
 * and replace it with the second digit, oct means take the octal of the number 
 * on R0 and place that number in R0, bksp means divide R0 by 10 and round down, 
 * R0 is an integer, sum all of the numbers in the list and call that part 1
 * print the list of unique nunbers
 * print out the combinations as you try them
 * print the instructions before you start the combinations
 * there are several instructions in the text file on the same line, each 
 * instruction is encased in [], there is a space between each instruction, 
 * between each [] set
 */

import * as fs from 'fs';
import * as path from 'path';

function main() {
    const args = process.argv.slice(2);
    if (args.length === 0) {
        console.error("Please provide a filename as a command line argument.");
        process.exit(1);
    }

    const filePath = path.resolve(args[0]);
    let fileContent: string;

    try {
        fileContent = fs.readFileSync(filePath, 'utf8').trim();
    } catch (err) {
        console.error(`Error reading file: ${err}`);
        process.exit(1);
    }

    // Use a global regex to find ALL content inside brackets []
    const regex = /\[(.*?)\]/g;
    const instructions: string[] = [];
    let match;

    while ((match = regex.exec(fileContent)) !== null) {
        // match[1] is the content inside the brackets
        instructions.push(match[1]);
    }

    if (instructions.length === 0) {
        console.error("No instructions found within brackets [].");
        process.exit(1);
    }
    
    // Print the instructions before starting combinations
    console.log("Instructions found:", instructions);
    console.log("--------------------------------------------------");

    const uniqueNumbers: number[] = [];

    function applyInstruction(currentR0: number, inst: string): number {
        // Replacement rule: digit1 -> digit2
        if (inst.includes('->')) {
            const [from, to] = inst.split('->').map(s => s.trim());
            const sR0 = currentR0.toString();
            const newSR0 = sR0.split('').map(char => char === from ? to : char).join('');
            return parseInt(newSR0, 10) || 0;
        }

        // Multiplication rule: * number
        if (inst.startsWith('*')) {
            const num = parseInt(inst.substring(1));
            return currentR0 * num;
        }

        // Division rule: / number
        if (inst.startsWith('/')) {
            const num = parseInt(inst.substring(1));
            return Math.floor(currentR0 / num);
        }

        // Octal rule: oct
        if (inst === 'oct') {
            const octalStr = currentR0.toString(8);
            return parseInt(octalStr, 10);
        }

        // Backspace rule: bksp
        if (inst === 'bksp') {
            return Math.floor(currentR0 / 10);
        }

        // Number rule: multiply R0 by 10 and add the number
        const num = parseInt(inst);
        if (!isNaN(num)) {
            return (currentR0 * 10) + num;
        }

        return currentR0;
    }

    function runSequence(seq: string[]) {
        let R0 = 0;
        for (const inst of seq) {
            R0 = applyInstruction(R0, inst);
        }
        
        console.log(`Trying: [${seq.join(', ')}] -> Result: ${R0}`);

        if (!uniqueNumbers.includes(R0)) {
            uniqueNumbers.push(R0);
        }
    }

    const instrCount = instructions.length;

    // 1-step combinations
    for (let i = 0; i < instrCount; i++) {
        runSequence([instructions[i]]);
    }

    // 2-step combinations
    for (let i = 0; i < instrCount; i++) {
        for (let j = 0; j < instrCount; j++) {
            runSequence([instructions[i], instructions[j]]);
        }
    }

    // 3-step combinations
    for (let i = 0; i < instrCount; i++) {
        for (let j = 0; j < instrCount; j++) {
            for (let k = 0; k < instrCount; k++) {
                runSequence([instructions[i], instructions[j], instructions[k]]);
            }
        }
    }

    console.log("\n--- Final Results ---");
    console.log("Unique Numbers:", uniqueNumbers);

    const part1 = uniqueNumbers.reduce((acc, curr) => acc + curr, 0);
    console.log(`Part 1: ${part1}`);
}

main();
