#![feature(naked_functions)]
use std::arch::asm;

const DEFAULT_STACK_SIZE: usize = 1024 * 1024 * 2;
const MAX_THREADS: usize = 4;

static mut RUNTIME: usize = 0;

pub struct Runtime {
    threads: Vec<Thread>,
    current: usize,
}

enum State {
    Available,
    Pending,
    Running,
    Ready,
}
#[derive(Debug, Default)]
#[repr(C)]
struct ThreadContext {
    rbp: u64, //chose this since the machine running has word size of 64 bits
    rsp: u64,
    rbx: u64,
    r12: u64,
    r13: u64,
    r14: u64,
    r15: u64,
}

struct Thread {
    stack: Vec<u8>,
    ctx: ThreadContext,
    state: State,
}

impl Thread {
    fn new() -> Self {
        Thread {
            stack: vec![0_u8; DEFAULT_STACK_SIZE],
            ctx: ThreadContext::default(),
            state: State::Available,
        }
    }
}

// impl Runtime {
//     fn new() -> Self {
//         Runtime {
//             threads: vec![Thread::new(); MAX_THREADS],
//             current: 0,
//         }
//     }
// }

fn main() {
    println!("Hello, world!");
}
