/// V1: Inline immediate operands.
///
/// Instead of loading the constant 1 from a register on every iteration,
/// encode it directly in the instruction. The IntAddImm instruction carries
/// its second operand as an immediate value, eliminating one register read.
///
/// Per iteration: 4 dispatches (IntLt, JumpIfFalse, IntAdd, IntAddImm, Jump)
/// Wait — that's 5. But we save a register read in IntAddImm vs IntAdd with
/// a register holding 1. The dispatch count stays at 5 but the register
/// pressure and memory traffic are reduced.
///
/// Actually, re-examining: in the baseline, the constant 1 is hoisted into
/// r3 before the loop, so the baseline also has 5 dispatches. The improvement
/// here is in memory access (one fewer register read per iteration), not in
/// dispatch count. But we can also eliminate the Jump by using a backward
/// conditional branch pattern.
///
/// For this variant: we use IntAddImm and keep 4 dispatches by restructuring
/// the loop to avoid the separate Jump: test-at-bottom with JumpIfTrue.
///   IntAdd(sum), IntAddImm(i), IntLt, JumpIfTrue → 4 dispatches

#[derive(Clone, Copy)]
pub enum Instr {
    LoadConst { dst: u8, val: i64 },
    IntAdd { dst: u8, a: u8, b: u8 },
    IntAddImm { dst: u8, src: u8, imm: i64 },
    IntLt { dst: u8, a: u8, b: u8 },
    JumpIfTrue { cond: u8, target: u32 },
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
                Instr::IntAddImm { dst, src, imm } => {
                    self.regs[dst as usize] = self.regs[src as usize] + imm;
                    pc += 1;
                }
                Instr::IntLt { dst, a, b } => {
                    self.regs[dst as usize] =
                        if self.regs[a as usize] < self.regs[b as usize] { 1 } else { 0 };
                    pc += 1;
                }
                Instr::JumpIfTrue { cond, target } => {
                    if self.regs[cond as usize] != 0 {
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

/// Integer accumulation with inline immediates and test-at-bottom.
///
/// Bytecode:
///   r0=sum, r1=i, r2=N, r3=cmp
///   LoadConst r0, 0
///   LoadConst r1, 0
///   LoadConst r2, N
///   IntLt r3, r1, r2       ; initial check for N=0
///   JumpIfFalse r3, halt
///   loop (pc=5):
///     IntAdd r0, r0, r1    ; sum += i
///     IntAddImm r1, r1, 1  ; i += 1
///     IntLt r3, r1, r2     ; i < N?
///     JumpIfTrue r3, loop  ; if yes, continue
///   halt:
///     Halt r0
///
/// 4 dispatches per iteration: IntAdd, IntAddImm, IntLt, JumpIfTrue
pub fn run_int_accum(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },        // r0 = sum
        LoadConst { dst: 1, val: 0 },        // r1 = i
        LoadConst { dst: 2, val: n },        // r2 = N
        IntLt { dst: 3, a: 1, b: 2 },       // initial guard
        JumpIfFalse { cond: 3, target: 9 },  // skip if N <= 0
        // loop body (pc=5):
        IntAdd { dst: 0, a: 0, b: 1 },      // sum += i
        IntAddImm { dst: 1, src: 1, imm: 1 }, // i += 1
        IntLt { dst: 3, a: 1, b: 2 },       // r3 = i < N
        JumpIfTrue { cond: 3, target: 5 },  // if true, loop
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}
