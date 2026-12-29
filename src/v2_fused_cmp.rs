/// V2: Fused compare-and-branch.
///
/// Instead of IntLt + JumpIfTrue (two dispatches, one temporary register),
/// use JumpIfLt which compares and branches in a single dispatch.
///
/// Per iteration: 4 dispatches (IntAdd, IntAdd, JumpIfLt, Jump)
/// Wait — with baseline's test-at-top pattern:
///   JumpIfLt (compare+branch), IntAdd, IntAdd, Jump = 4 dispatches
/// But this is the same count as V1 with different instruction mix.
///
/// Actually, with test-at-bottom:
///   IntAdd, IntAdd, JumpIfLt(back) = 3 dispatches!
///   But we need the increment too: IntAdd(sum), IntAdd(i), JumpIfLt = only 3 dispatches
///   if we keep the constant 1 in a register.
///
/// So: 3 dispatches with test-at-bottom + fused compare-branch.

#[derive(Clone, Copy)]
pub enum Instr {
    LoadConst { dst: u8, val: i64 },
    IntAdd { dst: u8, a: u8, b: u8 },
    JumpIfLt { a: u8, b: u8, target: u32 },
    JumpIfGe { a: u8, b: u8, target: u32 },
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

/// Integer accumulation with fused compare-and-branch.
///
/// Bytecode (test-at-bottom):
///   r0=sum, r1=i, r2=N, r3=1
///   LoadConst r0, 0
///   LoadConst r1, 0
///   LoadConst r2, N
///   LoadConst r3, 1
///   JumpIfGe r1, r2, halt    ; guard for N <= 0
///   loop (pc=5):
///     IntAdd r0, r0, r1      ; sum += i
///     IntAdd r1, r1, r3      ; i += 1
///     JumpIfLt r1, r2, loop  ; if i < N, continue
///   halt:
///     Halt r0
///
/// 3 dispatches per iteration (all in the loop): IntAdd, IntAdd, JumpIfLt
/// (Technically 4 if counting the eliminated Jump; but test-at-bottom
/// removes it. The count is 3.)
pub fn run_int_accum(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },            // r0 = sum
        LoadConst { dst: 1, val: 0 },            // r1 = i
        LoadConst { dst: 2, val: n },            // r2 = N
        LoadConst { dst: 3, val: 1 },            // r3 = 1
        JumpIfGe { a: 1, b: 2, target: 8 },     // guard
        // loop (pc=5):
        IntAdd { dst: 0, a: 0, b: 1 },          // sum += i
        IntAdd { dst: 1, a: 1, b: 3 },          // i += 1
        JumpIfLt { a: 1, b: 2, target: 5 },     // if i < N, loop
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}
