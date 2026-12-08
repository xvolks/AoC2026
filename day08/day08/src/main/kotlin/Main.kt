package org.xvolks.aoc2026.day08

import java.io.File;
import kotlin.system.exitProcess

//TIP To <b>Run</b> code, press <shortcut actionId="Run"/> or
// click the <icon src="AllIcons.Actions.Execute"/> icon in the gutter.
fun main(args: Array<String>) {
    if (args.size != 1) {
        println("Usage: java -jar day08.jar puzzle.txt")
        return
    }
    val lines = readFile(args[0])
    var seed = ""
    var start = 0
    var len = 0
    for (line in  lines) {
        if (line.startsWith("Seed:")) {
            seed = line.substringAfter("Seed:", "")
        } else if (line.startsWith("Password start:")) {
            start = line
                .substringAfter("Password start:", "")
                .trim()
                .toInt()
        } else if (line.startsWith("Password length:")) {
            len = line
                .substringAfter("Password length:", "")
                .trim()
                .toInt()
        } else {
            println("Invalid line: $line")
            exitProcess(1)
        }
    }
    println("Result: ${solvePart1(seed, start, len)}")
}

fun takeLetters(phrase: String, start: Int): String {
    return phrase.substring(start, 2*start)
}

fun solvePart1(seed: String, start: Int, length: Int): String {
    var phrase = seed
    for (i in 0 until start + length) {
        var letters = takeLetters(phrase, i)
        letters = letters.reversed()
        phrase += letters
        if (phrase.length >= start + length) {
            return phrase.substring(start, start + length)
        }
    }
    return "INVALID"
}

fun readFile(filename: String): List<String> {
    val file = File(filename)
    return file.readLines()
}