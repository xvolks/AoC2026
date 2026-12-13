#!/usr/bin/env python3

import sys
import dataclasses
from pathlib import Path
from enum import Enum, auto
from typing import Optional

# Can we put bounds to input for an output value?
#
#  0 acc = acc + 48 if acc < 460
#  1 acc = 1538 - acc
#  2 acc = 2109 - acc if acc > 1055
#  3 acc = acc + 513
#  4 acc = acc + -8 if acc > 1554
#  5 acc = 3937 - acc
#  6 acc = 4773 - acc if acc > 2385
#  7 acc = acc + 1 if acc > 2380
#  8 acc = 4765 - acc if acc < 2382
#  9 acc = acc + -1 if acc < 2384
# 10 acc = 4769 - acc if acc < 2385
# 11 acc = acc + -359
#
# Reversing the operations with an output of A = 2026.
# 11 acc = 2026 + 359  = 2385
# 10 acc = 4769 - 2385 = 2384 (if acc < 2385) 2384 | 2385
#  9 acc = 2385 + 1    = 2386 (if acc < 2384) 2384 | 2385
#  8 acc = 4765 - 2385 = 2380 (if acc < 2382)  --  | 2385 | 2380
#  7 acc = 2385 - 1    = 2384 (if acc > 2380)      | 2384 | 2380
#  6 acc = 4773 - 2384 = 2389 (if acc > 2385)      | 2389 | 2380
#  5 acc = 3937 - 2384 = 1548                      | 1548 | 1557
#  4 acc = 1548 + 8    = 1556 (if acc > 1554)      | 1548 | 1557
#  3 acc = 1548 - 513  = 1035                      | 1035 | 1044
#  2 acc = 2109 - 1035 = 1074 (if acc > 1055)      | 1074 | 1065
#  1 acc = 1538 - 1074 =  464                      |  464 |  473
#  0 acc =  464 - 48   =  416 (if acc < 460)       |  416 |  425


class InstructionType(Enum):
    AddToAcc       = auto()
    SubstractAcc   = auto()
    AddToAccIf     = auto()
    SubstractAccIf = auto()


class CondStatus(Enum):
    Nope           = auto()
    Performed      = auto()
    Falsy          = auto()

    def __str__(self):
        match self:
            case CondStatus.Nope:
                return "🦽"
            case CondStatus.Performed:
                return "✅"
            case CondStatus.Falsy:
                return "❌"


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

    def execute(self, acc: int) -> (int, CondStatus):
        match self.itype:
            case InstructionType.AddToAcc:
                return (acc + self.operand, CondStatus.Nope)
            case InstructionType.AddToAccIf:
                if self.gt:
                    if acc > self.if_operand:
                        return (acc + self.operand, CondStatus.Performed)
                else:
                    if acc < self.if_operand:
                        return (acc + self.operand, CondStatus.Performed)
                return (acc, CondStatus.Falsy)
            case InstructionType.SubstractAcc:
                return (self.operand - acc, CondStatus.Nope)
            case InstructionType.SubstractAccIf:
                if self.gt:
                    if acc > self.if_operand:
                        return (self.operand - acc, CondStatus.Performed)
                else:
                    if acc < self.if_operand:
                        return (self.operand - acc, CondStatus.Performed)
                return (acc, CondStatus.Falsy)

    def cond(self, acc: int) -> bool:
        if self.gt:
            return acc > self.if_operand
        else:
            return acc < self.if_operand

    def reverse_execute(self, candidates: set[int]) -> set[int]:
        # print(f"{self.itype}")
        # Start with operations that do not change the number of
        # candidates for next (previous) round
        # the first 2 operations are the inverse of the forward
        # pass to retreive the original value
        match self.itype:
            case InstructionType.AddToAcc:
                return list(map(lambda acc: acc - self.operand, candidates))
            case InstructionType.SubstractAcc:
                return list(map(lambda acc: self.operand - acc, candidates))
            case InstructionType.SubstractAccIf:
                # 1. Look at the condition
                # 2. Look at the operation to do
                # 3. Perform the operation for all candidates
                # 4. Discard all results that gives an out of range
                def ope(self, acc: int) -> int:
                    L = self.operand - acc
                    if self.cond(L):
                        return L
                    return acc

                temp = set()
                for c in candidates:
                    val = ope(self, c)
                    # print(f"{c} -> {val}")
                    check = self.execute(val)[0]
                    if check == val or check == c:
                        temp.add(val)
                    if val != c:
                        # can this gives a mirror value
                        if not self.cond(c):
                            temp.add(c)
                return temp

            case InstructionType.AddToAccIf:
                # Do domthing similar for the operation add
                def ope(self, acc: int) -> int:
                    L = acc - self.operand
                    if self.cond(L):
                        return L
                    return acc

                temp = set()
                for c in candidates:
                    val = ope(self, c)
                    check = self.execute(val)[0]
                    if check == val or check == c:
                        temp.add(val)
                    if val != c:
                        # can this gives a mirror value
                        if not self.cond(c):
                            temp.add(c)
                return temp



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
    back_propagation: set[int] = None
    trace: bool = False

    def execute(self) -> int:
        for instruction in self.instructions:
            if self.trace:
                s = f"{self.pc:04d}: {str(instruction)}"
                s = f"{s:36} acc={self.acc:>4}"
            (self.acc, cond_status) = instruction.execute(self.acc)
            if self.trace:
                s += f" {str(cond_status)} after acc={self.acc:>4}"
                print(f"[TRACE] {s}")
            self.pc += 1
        return self.acc

    def reverse_execute(self) -> int:
        # starting with last round, and numerate them like in forward pass
        # to make sense of the result easier
        round = len(self.instructions)-1
        for instruction in reversed(self.instructions):
            print(f"Compute round #{round} with {len(self.back_propagation)} candidates")
            self.back_propagation = instruction.reverse_execute(
                self.back_propagation)
            self.pc += 1
            # print(f"candidates at round: #{round}, {self.back_propagation[round-1]}")
            assert(round >= 0)
            round -= 1
        return self.back_propagation

    @staticmethod
    def build(start_value: Optional[int]) -> Self:
        if start_value is None:
            start_value = 2026
        return Cpu(0, start_value, [], set())


def load_puzzle(filename: str, start_value: Optional[int]=None) -> Cpu:
    cpu = Cpu.build(start_value)
    file = Path(filename)
    with file.open("r") as f:
        lines = map(lambda l: l.strip(), f.readlines())
        for line in lines:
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
    cpu.back_propagation = [2026]
    bp = cpu.reverse_execute()
    r = len(bp)
    lst = sorted(bp)
    print(f"final round {r} items")

    print(f"{lst}")
    print(f"Result: {r}")

    # Verification
    cpu.trace = False
    wrong = 0
    for i in lst:
        cpu.acc = i
        val = cpu.execute()
        if val != 2026:
            print(f"entry {i} was wrong, gave: {val} at exit")
            wrong += 1

    print(f"Real Result: {r-wrong}")


if __name__ == "__main__":
    main()
