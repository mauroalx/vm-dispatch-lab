/// Ablation variants: isolate each optimization technique independently.

#[derive(Clone, Copy)]
pub enum Instr {
    LoadConst { dst: u8, val: i64 },
    IntAdd { dst: u8, a: u8, b: u8 },
    IntAddImm { dst: u8, src: u8, imm: i64 },
    IntLt { dst: u8, a: u8, b: u8 },
    IntMul { dst: u8, a: u8, b: u8 },
    IntDiv { dst: u8, a: u8, b: u8 },
    ArrayLoad { dst: u8, idx: u8 },
    JumpIfFalse { cond: u8, target: u32 },
    JumpIfTrue { cond: u8, target: u32 },
    JumpIfLt { a: u8, b: u8, target: u32 },
    JumpIfGe { a: u8, b: u8, target: u32 },
    Jump { target: u32 },
    Halt { result: u8 },
}

struct Vm {
    regs: Vec<i64>,
    code: Vec<Instr>,
    array: Vec<i64>,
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
                Instr::IntAddImm { dst, src, imm } => {
                    self.regs[dst as usize] = self.regs[src as usize] + imm;
                    pc += 1;
                }
                Instr::IntMul { dst, a, b } => {
                    self.regs[dst as usize] = self.regs[a as usize] * self.regs[b as usize];
                    pc += 1;
                }
                Instr::IntDiv { dst, a, b } => {
                    self.regs[dst as usize] = self.regs[a as usize] / self.regs[b as usize];
                    pc += 1;
                }
                Instr::IntLt { dst, a, b } => {
                    self.regs[dst as usize] =
                        if self.regs[a as usize] < self.regs[b as usize] { 1 } else { 0 };
                    pc += 1;
                }
                Instr::ArrayLoad { dst, idx } => {
                    let i = self.regs[idx as usize] as usize;
                    self.regs[dst as usize] = self.array[i];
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

/// A_imm: ONLY inline immediates (test-at-top, no fused compare).
/// IntLt, JumpIfFalse, IntAdd(sum), IntAddImm(i), Jump = 5 dispatches.
/// Isolates: register-read reduction from immediate operand.
pub fn run_a_imm(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum
        LoadConst { dst: 1, val: 0 },     // r1 = i
        LoadConst { dst: 2, val: n },     // r2 = N
        // loop (pc=3):
        IntLt { dst: 3, a: 1, b: 2 },    // r3 = i < N
        JumpIfFalse { cond: 3, target: 8 },
        IntAdd { dst: 0, a: 0, b: 1 },   // sum += i
        IntAddImm { dst: 1, src: 1, imm: 1 }, // i += 1 (immediate)
        Jump { target: 3 },
        Halt { result: 0 },
    ];
    let mut vm = Vm { regs: vec![0; 8], code, array: vec![] };
    vm.run()
}

/// A_bottom: ONLY test-at-bottom (no immediates, no fused compare).
/// IntAdd(sum), IntAdd(i), IntLt, JumpIfTrue = 4 dispatches.
/// Isolates: elimination of unconditional Jump.
pub fn run_a_bottom(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum
        LoadConst { dst: 1, val: 0 },     // r1 = i
        LoadConst { dst: 2, val: n },     // r2 = N
        LoadConst { dst: 3, val: 1 },     // r3 = 1
        IntLt { dst: 4, a: 1, b: 2 },    // guard
        JumpIfFalse { cond: 4, target: 10 },
        // loop (pc=6):
        IntAdd { dst: 0, a: 0, b: 1 },   // sum += i
        IntAdd { dst: 1, a: 1, b: 3 },   // i += 1
        IntLt { dst: 4, a: 1, b: 2 },    // i < N?
        JumpIfTrue { cond: 4, target: 6 }, // loop back
        Halt { result: 0 },
    ];
    let mut vm = Vm { regs: vec![0; 8], code, array: vec![] };
    vm.run()
}

/// A_fused: ONLY fused compare-and-branch (test-at-top, still has Jump).
/// JumpIfGe(exit), IntAdd(sum), IntAdd(i), Jump = 4 dispatches.
/// Isolates: compare+branch fusion.
pub fn run_a_fused(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum
        LoadConst { dst: 1, val: 0 },     // r1 = i
        LoadConst { dst: 2, val: n },     // r2 = N
        LoadConst { dst: 3, val: 1 },     // r3 = 1
        // loop (pc=4):
        JumpIfGe { a: 1, b: 2, target: 8 }, // fused: if i >= N, exit
        IntAdd { dst: 0, a: 0, b: 1 },   // sum += i
        IntAdd { dst: 1, a: 1, b: 3 },   // i += 1
        Jump { target: 4 },              // back to loop
        Halt { result: 0 },
    ];
    let mut vm = Vm { regs: vec![0; 8], code, array: vec![] };
    vm.run()
}

/// A_imm_fused: Immediates + fused compare-branch (NO test-at-bottom).
/// JumpIfGe(exit), IntAdd(sum), IntAddImm(i), Jump = 4 dispatches.
/// Isolates: imm + fused without loop inversion.
pub fn run_a_imm_fused(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum
        LoadConst { dst: 1, val: 0 },     // r1 = i
        LoadConst { dst: 2, val: n },     // r2 = N
        // loop (pc=3):
        JumpIfGe { a: 1, b: 2, target: 7 }, // fused: if i >= N, exit
        IntAdd { dst: 0, a: 0, b: 1 },   // sum += i
        IntAddImm { dst: 1, src: 1, imm: 1 }, // i += 1 (immediate)
        Jump { target: 3 },              // back to loop
        Halt { result: 0 },
    ];
    let mut vm = Vm { regs: vec![0; 8], code, array: vec![] };
    vm.run()
}

/// Array-access workload: sum += array[i]; i += 1
/// V0 style: IntLt, JumpIfFalse, ArrayLoad, IntAdd(sum), IntAdd(i), Jump = 6 dispatches
pub fn run_array_v0(array: &[i64], n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum
        LoadConst { dst: 1, val: 0 },     // r1 = i
        LoadConst { dst: 2, val: n },     // r2 = N
        LoadConst { dst: 3, val: 1 },     // r3 = 1
        // loop (pc=4):
        IntLt { dst: 4, a: 1, b: 2 },    // r4 = i < N
        JumpIfFalse { cond: 4, target: 10 },
        ArrayLoad { dst: 5, idx: 1 },     // r5 = array[i]
        IntAdd { dst: 0, a: 0, b: 5 },   // sum += r5
        IntAdd { dst: 1, a: 1, b: 3 },   // i += 1
        Jump { target: 4 },
        Halt { result: 0 },
    ];
    let mut vm = Vm { regs: vec![0; 8], code, array: array.to_vec() };
    vm.run()
}

/// Array-access, V3 style: ArrayLoad, IntAdd, IntAddImm, JumpIfLt = 4 dispatches
pub fn run_array_v3(array: &[i64], n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum
        LoadConst { dst: 1, val: 0 },     // r1 = i
        LoadConst { dst: 2, val: n },     // r2 = N
        JumpIfGe { a: 1, b: 2, target: 8 },
        // loop (pc=4):
        ArrayLoad { dst: 3, idx: 1 },     // r3 = array[i]
        IntAdd { dst: 0, a: 0, b: 3 },   // sum += r3
        IntAddImm { dst: 1, src: 1, imm: 1 }, // i += 1
        JumpIfLt { a: 1, b: 2, target: 4 },
        Halt { result: 0 },
    ];
    let mut vm = Vm { regs: vec![0; 8], code, array: array.to_vec() };
    vm.run()
}

/// Heavy computation: sum += i*i + i/3; i += 1
/// V0 style: IntLt, JumpIfFalse, IntMul, IntDiv, IntAdd, IntAdd(sum), IntAdd(i), Jump = 8 disp
pub fn run_heavy_v0(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum
        LoadConst { dst: 1, val: 0 },     // r1 = i
        LoadConst { dst: 2, val: n },     // r2 = N
        LoadConst { dst: 3, val: 1 },     // r3 = 1
        LoadConst { dst: 6, val: 3 },     // r6 = 3
        // loop (pc=5):
        IntLt { dst: 7, a: 1, b: 2 },    // r7 = i < N
        JumpIfFalse { cond: 7, target: 13 },
        IntMul { dst: 4, a: 1, b: 1 },   // r4 = i*i
        IntDiv { dst: 5, a: 1, b: 6 },   // r5 = i/3
        IntAdd { dst: 4, a: 4, b: 5 },   // r4 = i*i + i/3
        IntAdd { dst: 0, a: 0, b: 4 },   // sum += r4
        IntAdd { dst: 1, a: 1, b: 3 },   // i += 1
        Jump { target: 5 },
        Halt { result: 0 },
    ];
    let mut vm = Vm { regs: vec![0; 8], code, array: vec![] };
    vm.run()
}

/// Heavy computation, V3 style: IntMul, IntDiv, IntAdd, IntAdd(sum), IntAddImm(i), JumpIfLt = 6
pub fn run_heavy_v3(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },     // r0 = sum
        LoadConst { dst: 1, val: 0 },     // r1 = i
        LoadConst { dst: 2, val: n },     // r2 = N
        LoadConst { dst: 6, val: 3 },     // r6 = 3
        JumpIfGe { a: 1, b: 2, target: 10 },
        // loop (pc=5):
        IntMul { dst: 4, a: 1, b: 1 },   // r4 = i*i
        IntDiv { dst: 5, a: 1, b: 6 },   // r5 = i/3
        IntAdd { dst: 4, a: 4, b: 5 },   // r4 = i*i + i/3
        IntAdd { dst: 0, a: 0, b: 4 },   // sum += r4
        IntAddImm { dst: 1, src: 1, imm: 1 },
        JumpIfLt { a: 1, b: 2, target: 5 },
        Halt { result: 0 },
    ];
    let mut vm = Vm { regs: vec![0; 8], code, array: vec![] };
    vm.run()
}

pub fn expected_heavy(n: i64) -> i64 {
    let mut sum: i64 = 0;
    for i in 0..n {
        sum += i * i + i / 3;
    }
    sum
}
