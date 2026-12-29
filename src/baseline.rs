/// V0: Baseline switch-dispatch register-based bytecode interpreter.
///
/// A conventional implementation with separate instructions for each operation.
/// Per iteration of the integer accumulation loop: 5 dispatches
///   IntLt, JumpIfFalse, IntAdd(sum), IntAdd(i), Jump

#[derive(Clone, Copy)]
pub enum Instr {
    LoadConst { dst: u8, val: i64 },
    IntAdd { dst: u8, a: u8, b: u8 },
    IntLt { dst: u8, a: u8, b: u8 },
    IntRem { dst: u8, a: u8, b: u8 },
    IntSub { dst: u8, a: u8, b: u8 },
    IntMul { dst: u8, a: u8, b: u8 },
    IntEq { dst: u8, a: u8, b: u8 },
    JumpIfFalse { cond: u8, target: u32 },
    JumpIfTrue { cond: u8, target: u32 },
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
                Instr::IntLt { dst, a, b } => {
                    self.regs[dst as usize] =
                        if self.regs[a as usize] < self.regs[b as usize] { 1 } else { 0 };
                    pc += 1;
                }
                Instr::IntEq { dst, a, b } => {
                    self.regs[dst as usize] =
                        if self.regs[a as usize] == self.regs[b as usize] { 1 } else { 0 };
                    pc += 1;
                }
                Instr::JumpIfFalse { cond, target } => {
                    if self.regs[cond as usize] == 0 {
                        pc = target as usize;
                    } else {
                        pc += 1;
                    }
                }
                Instr::JumpIfTrue { cond, target } => {
                    if self.regs[cond as usize] != 0 {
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

/// Integer accumulation: sum = 0; i = 0; while i < N { sum += i; i += 1 }
/// Registers: r0=sum, r1=i, r2=N, r3=1, r4=cmp_result
/// 5 dispatches per iteration: IntLt, JumpIfFalse, IntAdd, IntAdd, Jump
pub fn run_int_accum(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum = 0
        LoadConst { dst: 1, val: 0 },     // r1 = i = 0
        LoadConst { dst: 2, val: n },     // r2 = N
        LoadConst { dst: 3, val: 1 },     // r3 = 1
        // loop header (pc=4):
        IntLt { dst: 4, a: 1, b: 2 },    // r4 = i < N
        JumpIfFalse { cond: 4, target: 9 }, // if !r4, goto halt
        IntAdd { dst: 0, a: 0, b: 1 },   // sum += i
        IntAdd { dst: 1, a: 1, b: 3 },   // i += 1
        Jump { target: 4 },              // goto loop header
        // end (pc=9):
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}

/// Conditional: sum=0; i=0; while i<N { if i%2==0 { sum+=i } else { sum-=1 }; i+=1 }
/// 8 dispatches per iteration
pub fn run_conditional(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum
        LoadConst { dst: 1, val: 0 },     // r1 = i
        LoadConst { dst: 2, val: n },     // r2 = N
        LoadConst { dst: 3, val: 1 },     // r3 = 1
        LoadConst { dst: 4, val: 2 },     // r4 = 2
        // loop (pc=5):
        IntLt { dst: 5, a: 1, b: 2 },    // r5 = i < N
        JumpIfFalse { cond: 5, target: 15 },
        IntRem { dst: 5, a: 1, b: 4 },   // r5 = i % 2
        IntEq { dst: 5, a: 5, b: 6 },    // r5 = (i%2 == 0)  [r6 is 0 from init]
        JumpIfFalse { cond: 5, target: 12 },
        IntAdd { dst: 0, a: 0, b: 1 },   // sum += i
        Jump { target: 13 },
        // else (pc=12):
        IntSub { dst: 0, a: 0, b: 3 },   // sum -= 1
        // endif (pc=13):
        IntAdd { dst: 1, a: 1, b: 3 },   // i += 1
        Jump { target: 5 },
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}

pub fn expected_conditional(n: i64) -> i64 {
    let mut sum: i64 = 0;
    for i in 0..n {
        if i % 2 == 0 {
            sum += i;
        } else {
            sum -= 1;
        }
    }
    sum
}

/// Nested: sum=0; for i in 0..outer { for j in 0..inner { sum += i + j } }
/// Outer loop: 5 dispatches per outer iter (excluding inner)
/// Inner loop: 7 dispatches per inner iter
pub fn run_nested(outer: i64, inner: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },        // r0 = sum
        LoadConst { dst: 1, val: 0 },        // r1 = i (outer)
        LoadConst { dst: 2, val: outer },    // r2 = outer limit
        LoadConst { dst: 3, val: 1 },        // r3 = 1
        LoadConst { dst: 6, val: inner },    // r6 = inner limit
        // outer loop (pc=5):
        IntLt { dst: 7, a: 1, b: 2 },       // r7 = i < outer
        JumpIfFalse { cond: 7, target: 16 },
        LoadConst { dst: 4, val: 0 },        // r4 = j = 0
        // inner loop (pc=8):
        IntLt { dst: 7, a: 4, b: 6 },       // r7 = j < inner
        JumpIfFalse { cond: 7, target: 14 },
        IntAdd { dst: 5, a: 1, b: 4 },      // r5 = i + j
        IntAdd { dst: 0, a: 0, b: 5 },      // sum += r5
        IntAdd { dst: 4, a: 4, b: 3 },      // j += 1
        Jump { target: 8 },
        // end inner (pc=14):
        IntAdd { dst: 1, a: 1, b: 3 },      // i += 1
        Jump { target: 5 },
        // end outer (pc=16):
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}

pub fn expected_nested(outer: i64, inner: i64) -> i64 {
    let mut sum: i64 = 0;
    for i in 0..outer {
        for j in 0..inner {
            sum += i + j;
        }
    }
    sum
}
