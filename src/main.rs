#![no_main]
#![no_std]
//#![feature(alloc)]
#![feature(alloc_error_handler)]
#![feature(extract_if)]
#![feature(unsigned_signed_diff)]

extern crate alloc;
use alloc::vec::Vec;


const BUF_SIZE: usize = 1024;

use panic_halt as _;

use cortex_m_rt::entry;
use cortex_m::{asm,iprintln, Peripherals};

use cortex_m_semihosting::{syscall,hprintln};

use core::alloc::GlobalAlloc;
use core::alloc::Layout;
use alloc_cortex_m::CortexMHeap;



#[global_allocator]
static ALLOCATOR: CortexMHeap = CortexMHeap::empty();

const HEAP_SIZE: usize = 1024*40; // in bytes

mod day1;

#[alloc_error_handler]
fn alloc_error(_layout: Layout) -> ! {
    asm::bkpt();

    loop {}
}


#[entry]
fn main() -> ! {
    // let heap_start: usize = 0x20001000; // Leave 4K for stack
    // let heap_size: usize = 0xB000;// 44K heap
    unsafe { ALLOCATOR.init(cortex_m_rt::heap_start() as usize, HEAP_SIZE) }
    let mut p = Peripherals::take().unwrap();
    let mut stim = &mut p.ITM.stim[0];

    iprintln!(stim, "Hello, world!");

    let (t1,t2) = day1::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\sample_data\day1.txt");
    if t1 != 186276 && t2 != 193050 {
        panic!("Test failed, T1: {t1}, T2: {t2}");
    }
    let (r1,r2) = day1::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\data\day1.txt");
    iprintln!(stim, "Day 1 pt1: {}, Day 1 pt2: {}",r1,r2);
    // day2::run(&mut stim);
    // day3::run(&mut stim);
    // day4::run(&mut stim);
    // day5::run(&mut stim);

    loop {}
}

type Line = Vec<u8>;

fn read_from_system(path: &str,capacity:usize) -> Vec<Line> {
    let mut read = 0;
    let mut res: Vec<Line> = Vec::with_capacity(capacity);
    let mut line_buffer: Line = Vec::with_capacity(BUF_SIZE*2);

    hprintln!("Initialized vec of capacity {}",BUF_SIZE*2);
    // Read into buffer, scan for double newline, then parse the previous items and sum them into a single value
    unsafe  {
        let fh = syscall!(OPEN,path.as_ptr(),0,path.len());
        while read < BUF_SIZE {
            let buf: [u8;BUF_SIZE] = [0;BUF_SIZE];
            read = syscall!(READ, fh, buf.as_ptr(), BUF_SIZE);
            // hprintln!("Read: {}, Buffer: {:?}",read,core::str::from_utf8(&buf).unwrap());
            for b in buf.iter() {
                match b {
                    b'\n' => {
                        if !line_buffer.is_empty(){
                            res.push(line_buffer);
                            line_buffer = Vec::with_capacity(BUF_SIZE*2);
                        }
                        // Push empty vec for newline
                        res.push(Vec::with_capacity(1));
                    },
                    &0 => {
                        // EOF
                        break                        
                    },
                    &32 => {
                        // Whitespace - skip
                    }
                     // Regular character
                    _ => line_buffer.push(*b)
                };
            }
        }
        if !line_buffer.is_empty(){
            res.push(line_buffer);
        }
        syscall!(CLOSE,fh);
    }
    hprintln!("Finished read");
    res
}