/// V3: Combined optimizations (immediates + fused compare-branch + test-at-bottom).
///
/// Uses IntAddImm for the increment and JumpIfLt for the compare-branch.
/// Per iteration: 3 dispatches (IntAdd, IntAddImm, JumpIfLt)

#[derive(Clone, Copy)]
pub enum Instr {
    LoadConst { dst: u8, val: i64 },
    IntAdd { dst: u8, a: u8, b: u8 },
    IntSub { dst: u8, a: u8, b: u8 },
    IntAddImm { dst: u8, src: u8, imm: i64 },
    IntRem { dst: u8, a: u8, b: u8 },
    IntEq { dst: u8, a: u8, b: u8 },
    IntMul { dst: u8, a: u8, b: u8 },
    JumpIfLt { a: u8, b: u8, target: u32 },
    JumpIfGe { a: u8, b: u8, target: u32 },
    JumpIfEq { a: u8, b: u8, target: u32 },
    JumpIfNe { a: u8, b: u8, target: u32 },
    JumpIfFalse { cond: u8, target: u32 },
    Jump { target: u32 },
    Halt { result: u8 },
}

struct Vm {
    regs: Vec<i64>,
    code: Vec<Instr>,
}

impl Vm {
    fn run(&mut self) -> i64 {
        let mut pc: usize = 0;
        loop {
            match self.code[pc] {
                Instr::LoadConst { dst, val } => {
                    self.regs[dst as usize] = val;
                    pc += 1;
                }
                Instr::IntAdd { dst, a, b } => {
                    self.regs[dst as usize] = self.regs[a as usize] + self.regs[b as usize];
                    pc += 1;
                }
                Instr::IntSub { dst, a, b } => {
                    self.regs[dst as usize] = self.regs[a as usize] - self.regs[b as usize];
                    pc += 1;
                }
                Instr::IntMul { dst, a, b } => {
                    self.regs[dst as usize] = self.regs[a as usize] * self.regs[b as usize];
                    pc += 1;
                }
                Instr::IntRem { dst, a, b } => {
                    self.regs[dst as usize] = self.regs[a as usize] % self.regs[b as usize];
                    pc += 1;
                }
                Instr::IntEq { dst, a, b } => {
                    self.regs[dst as usize] =
                        if self.regs[a as usize] == self.regs[b as usize] { 1 } else { 0 };
                    pc += 1;
                }
                Instr::IntAddImm { dst, src, imm } => {
                    self.regs[dst as usize] = self.regs[src as usize] + imm;
                    pc += 1;
                }
                Instr::JumpIfLt { a, b, target } => {
                    if self.regs[a as usize] < self.regs[b as usize] {
                        pc = target as usize;
                    } else {
                        pc += 1;
                    }
                }
                Instr::JumpIfGe { a, b, target } => {
                    if self.regs[a as usize] >= self.regs[b as usize] {
                        pc = target as usize;
                    } else {
                        pc += 1;
                    }
                }
                Instr::JumpIfEq { a, b, target } => {
                    if self.regs[a as usize] == self.regs[b as usize] {
                        pc = target as usize;
                    } else {
                        pc += 1;
                    }
                }
                Instr::JumpIfNe { a, b, target } => {
                    if self.regs[a as usize] != self.regs[b as usize] {
                        pc = target as usize;
                    } else {
                        pc += 1;
                    }
                }
                Instr::JumpIfFalse { cond, target } => {
                    if self.regs[cond as usize] == 0 {
                        pc = target as usize;
                    } else {
                        pc += 1;
                    }
                }
                Instr::Jump { target } => {
                    pc = target as usize;
                }
                Instr::Halt { result } => {
                    return self.regs[result as usize];
                }
            }
        }
    }
}

/// Integer accumulation: 3 dispatches per iteration.
///
/// Bytecode:
///   r0=sum, r1=i, r2=N
///   LoadConst r0, 0
///   LoadConst r1, 0
///   LoadConst r2, N
///   JumpIfGe r1, r2, halt
///   loop (pc=4):
///     IntAdd r0, r0, r1       ; sum += i
///     IntAddImm r1, r1, 1     ; i += 1
///     JumpIfLt r1, r2, loop   ; if i < N, continue
///   halt:
///     Halt r0
pub fn run_int_accum(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },
        LoadConst { dst: 1, val: 0 },
        LoadConst { dst: 2, val: n },
        JumpIfGe { a: 1, b: 2, target: 7 },
        IntAdd { dst: 0, a: 0, b: 1 },
        IntAddImm { dst: 1, src: 1, imm: 1 },
        JumpIfLt { a: 1, b: 2, target: 4 },
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}

/// Conditional: 5 dispatches per iteration (baseline had 8).
///
/// sum=0; i=0; while i<N { if i%2==0 { sum+=i } else { sum-=1 }; i+=1 }
///
/// Bytecode:
///   r0=sum, r1=i, r2=N, r3=2
///   loop:
///     IntRem r4, r1, r3       ; r4 = i % 2
///     JumpIfNe r4, r5, else   ; if r4 != 0, goto else  (r5 is 0 from init)
///     IntAdd r0, r0, r1       ; sum += i
///     Jump endif
///   else:
///     IntAddImm r0, r0, -1    ; sum -= 1
///   endif:
///     IntAddImm r1, r1, 1     ; i += 1
///     JumpIfLt r1, r2, loop   ; if i < N, continue
pub fn run_conditional(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },        // r0 = sum
        LoadConst { dst: 1, val: 0 },        // r1 = i
        LoadConst { dst: 2, val: n },        // r2 = N
        LoadConst { dst: 3, val: 2 },        // r3 = 2
        JumpIfGe { a: 1, b: 2, target: 12 }, // guard → Halt
        // loop (pc=5):
        IntRem { dst: 4, a: 1, b: 3 },      // r4 = i % 2
        JumpIfNe { a: 4, b: 5, target: 9 }, // if r4 != 0 (r5 is 0), else
        IntAdd { dst: 0, a: 0, b: 1 },      // sum += i
        Jump { target: 10 },
        // else (pc=9):
        IntAddImm { dst: 0, src: 0, imm: -1 }, // sum -= 1
        // endif (pc=10):
        IntAddImm { dst: 1, src: 1, imm: 1 }, // i += 1
        JumpIfLt { a: 1, b: 2, target: 5 }, // loop back
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}

/// Nested loop: 3 dispatches per inner iteration (baseline had ~7).
pub fn run_nested(outer: i64, inner: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },        // r0 = sum
        LoadConst { dst: 1, val: 0 },        // r1 = i (outer)
        LoadConst { dst: 2, val: outer },    // r2 = outer limit
        LoadConst { dst: 6, val: inner },    // r6 = inner limit
        JumpIfGe { a: 1, b: 2, target: 15 },
        // outer loop (pc=5):
        LoadConst { dst: 4, val: 0 },        // r4 = j = 0
        JumpIfGe { a: 4, b: 6, target: 12 },
        // inner loop (pc=7):
        IntAdd { dst: 5, a: 1, b: 4 },      // r5 = i + j
        IntAdd { dst: 0, a: 0, b: 5 },      // sum += r5
        IntAddImm { dst: 4, src: 4, imm: 1 }, // j += 1
        JumpIfLt { a: 4, b: 6, target: 7 }, // inner loop
        // end inner (pc=11) — but we continue to increment outer
        // fall through:
        // end inner (pc=12):
        IntAddImm { dst: 1, src: 1, imm: 1 }, // i += 1
        JumpIfLt { a: 1, b: 2, target: 5 }, // outer loop
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}
