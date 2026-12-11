#!/usr/bin/env python3

import sys
import dataclasses
from pathlib import Path
from enum import Enum, auto


class InstructionType(Enum):
    AddToAcc       = auto()
    SubstractAcc   = auto()
    AddToAccIf     = auto()
    SubstractAccIf = auto()


@dataclasses.dataclass
class Instruction:
    itype: InstructionType
    operand: int
    gt: bool = None
    if_operand: int = None

    def execute(self, acc: int) -> int:
        match self.itype:
            case InstructionType.AddToAcc:
                return acc + self.operand
            case InstructionType.AddToAccIf:
                if self.gt:
                    if acc > self.if_operand:
                        return acc + self.operand
                else:
                    if acc < self.if_operand:
                        return acc + self.operand
                return acc
            case InstructionType.SubstractAcc:
                return self.operand - acc
            case InstructionType.SubstractAccIf:
                if self.gt:
                    if acc > self.if_operand:
                        return self.operand - acc
                else:
                    if acc < self.if_operand:
                        return self.operand - acc
                return acc


    @staticmethod
    def build(line: str) -> Self:
        words = line.split(" ")
        # AddToAcc
        if words[2] == "acc":
            # no if
            if len(words) < 6:
                return Instruction(InstructionType.AddToAcc,
                                   int(words[4]))
            else:
                return Instruction(InstructionType.AddToAccIf,
                                   int(words[4]),
                                   words[7] == '>',
                                   int(words[8])
                                   )
        # SubstractAcc
        else:
            # no if
            if len(words) < 6:
                return Instruction(InstructionType.SubstractAcc,
                                   int(words[2]))
            else:
                return Instruction(InstructionType.SubstractAccIf,
                                   int(words[2]),
                                   words[7] == '>',
                                   int(words[8])
                                   )



@dataclasses.dataclass
class Cpu:
    pc: int
    acc: int
    instructions: list[Instruction]

    def execute(self) -> int:
        for instruction in self.instructions:
            self.acc = instruction.execute(self.acc)
            self.pc += 1
        return self.acc

    @staticmethod
    def build() -> Self:
        return Cpu(0, 2026, [])


def load_puzzle(filename: str) -> Cpu:
    cpu = Cpu.build()
    file = Path(filename)
    with file.open("r") as f:
        lines = map(lambda l: l.strip(), f.readlines())
        for line in lines:
            print(line)
            cpu.instructions.append(Instruction.build(line))
    return cpu


def main():
    if len(sys.argv) < 2:
        print(f"Usage: {sys.argv[0]} <puzzle.txt>")
        exit(1)

    cpu = load_puzzle(sys.argv[1])
    print(f"Result: {cpu.execute()}")


if __name__ == "__main__":
    main()
