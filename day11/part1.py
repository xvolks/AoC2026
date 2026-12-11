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

    def __repr__(self) -> str:
        def comp(self) -> str:
            if self.gt:
                return ">"
            else:
                return "<"

        s = "= "
        match self.itype:
            case InstructionType.AddToAcc:
                s += f"acc + {self.operand}"
            case InstructionType.AddToAccIf:
                s += f"acc + {self.operand}"
                s += f" if acc {comp(self)} {self.if_operand}"
            case InstructionType.SubstractAcc:
                s += f"{self.operand} - acc"
            case InstructionType.SubstractAccIf:
                s += f"{self.operand} - acc"
                s += f" if acc {comp(self)} {self.if_operand}"
        return s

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
    trace: bool = False

    def execute(self) -> int:
        for instruction in self.instructions:
            if self.trace:
                s = f"{self.pc:04d}: {str(instruction)}"
                s = f"{s:36} acc={self.acc:>4}"
            self.acc = instruction.execute(self.acc)
            if self.trace:
                s += f" after acc={self.acc:>4}"
                print(f"[TRACE] {s}")
            self.pc += 1
        return self.acc

    @staticmethod
    def build(start_value: int) -> Self:
        return Cpu(0, start_value, [])


def load_puzzle(filename: str, start_value: Optional[int]=None) -> Cpu:
    if start_value is None:
        start_value = 2026

    cpu = Cpu.build(start_value)
    file = Path(filename)
    with file.open("r") as f:
        lines = map(lambda l: l.strip(), f.readlines())
        for line in lines:
            # print(line)
            cpu.instructions.append(Instruction.build(line))
    return cpu


def main():
    if len(sys.argv) < 2:
        print(f"Usage: {sys.argv[0]} <puzzle.txt>")
        exit(1)

    if len(sys.argv) == 3:
        start_value = int(sys.argv[2])
    else:
        start_value = None

    cpu = load_puzzle(sys.argv[1], start_value)
    cpu.trace = True
    print(f"Result: {cpu.execute()}")


if __name__ == "__main__":
    main()
