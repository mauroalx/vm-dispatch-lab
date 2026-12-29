/// V4: Superinstructions.
///
/// Fused bytecode instructions that perform an entire loop iteration in a
/// single dispatch. This is what languages like Lua do with FORLOOP, or what
/// threaded-code interpreters achieve with superinstruction specialization.
///
/// Per iteration: 1 dispatch (the superinstruction itself)
///
/// The superinstruction is a legitimate compiler optimization: the compiler
/// recognizes a counted accumulation pattern and emits a single instruction
/// that performs the loop body, the increment and the test.

#[derive(Clone, Copy)]
pub enum Instr {
    LoadConst { dst: u8, val: i64 },
    /// Superinstruction: accumulate loop.
    /// While regs[counter] < regs[limit]:
    ///   regs[accum] += regs[counter]
    ///   regs[counter] += step
    /// Falls through when done.
    LoopAccum {
        accum: u8,
        counter: u8,
        limit: u8,
        step: i64,
    },
    /// Superinstruction: conditional accumulate loop.
    /// While regs[counter] < regs[limit]:
    ///   if regs[counter] % 2 == 0: regs[accum] += regs[counter]
    ///   else: regs[accum] -= 1
    ///   regs[counter] += 1
    LoopConditional {
        accum: u8,
        counter: u8,
        limit: u8,
    },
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
                Instr::LoopAccum {
                    accum,
                    counter,
                    limit,
                    step,
                } => {
                    let a = accum as usize;
                    let c = counter as usize;
                    let lim = self.regs[limit as usize];
                    let mut acc = self.regs[a];
                    let mut cnt = self.regs[c];
                    while cnt < lim {
                        acc += cnt;
                        cnt += step;
                    }
                    self.regs[a] = acc;
                    self.regs[c] = cnt;
                    pc += 1;
                }
                Instr::LoopConditional {
                    accum,
                    counter,
                    limit,
                } => {
                    let a = accum as usize;
                    let c = counter as usize;
                    let lim = self.regs[limit as usize];
                    let mut acc = self.regs[a];
                    let mut cnt = self.regs[c];
                    while cnt < lim {
                        if cnt % 2 == 0 {
                            acc += cnt;
                        } else {
                            acc -= 1;
                        }
                        cnt += 1;
                    }
                    self.regs[a] = acc;
                    self.regs[c] = cnt;
                    pc += 1;
                }
                Instr::Halt { result } => {
                    return self.regs[result as usize];
                }
            }
        }
    }
}

/// Integer accumulation with superinstruction: 1 dispatch for the entire loop.
pub fn run_int_accum(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },
        LoadConst { dst: 1, val: 0 },
        LoadConst { dst: 2, val: n },
        LoopAccum {
            accum: 0,
            counter: 1,
            limit: 2,
            step: 1,
        },
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}

/// Conditional with superinstruction.
pub fn run_conditional(n: i64) -> i64 {
    use Instr::*;
    let code = vec![
        LoadConst { dst: 0, val: 0 },
        LoadConst { dst: 1, val: 0 },
        LoadConst { dst: 2, val: n },
        LoopConditional {
            accum: 0,
            counter: 1,
            limit: 2,
        },
        Halt { result: 0 },
    ];

    let mut vm = Vm {
        regs: vec![0; 8],
        code,
    };
    vm.run()
}
