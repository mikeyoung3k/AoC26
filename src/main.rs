#![no_main]
#![no_std]
//#![feature(alloc)]
#![feature(alloc_error_handler)]

extern crate alloc;


const BUF_SIZE: usize = 1024;

use panic_itm as _;

use cortex_m_rt::{entry,exception, ExceptionFrame};
use cortex_m::{asm,iprintln, Peripherals};

use cortex_m_semihosting::{hprintln,hio};
use core::alloc::Layout;
use alloc_cortex_m::CortexMHeap;



#[global_allocator]
static ALLOCATOR: CortexMHeap = CortexMHeap::empty();

const HEAP_SIZE: usize = 1024*40; // in bytes

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;

#[alloc_error_handler]
fn alloc_error(_layout: Layout) -> ! {
    hprintln!("Alloc error");
    hprintln!("Layout: {:?}",_layout);
    asm::bkpt();

    loop {}
}

#[exception]
unsafe fn HardFault(ef: &ExceptionFrame) -> ! {
    if let Ok(mut hstdout) = hio::hstdout() {
        hprintln!("{:#?}",ef);
        // writeln!(hstdout, "{:#?}", ef).ok();
    }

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
    hprintln!("Hello world HPRINT");

    // let (t1,t2) = day1::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\sample_data\day1.txt");
    // if t1 != 186276 && t2 != 193050 {
    //     panic!("Test failed, T1: {t1}, T2: {t2}");
    // }
    // hprintln!("Tests passed for day 1");
    // let (r1,r2) = day1::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\data\day1.txt");
    // iprintln!(stim, "Day 1 pt1: {}, Day 1 pt2: {}",r1,r2);

    // let (t1,t2) = day2::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\sample_data\day2.txt");
    // iprintln!(stim, "Test results: t1 {t1}, t2 {t2}");
    // // Day 2 has different test data in pt 2 and I'm not set up to handle that properly. So I'll just ignore it unless it's an issue later on
    // // if t1 != 16 || t2 != 32 {
    // if  t2 != 32 {
    //     hprintln!("Test failed: T1 {t1} T2 {t2}");
    //     panic!("Test failed, T1: {t1}, T2: {t2}");
    // }
    // hprintln!("Tests passed for day 2");
    // let (r1,r2) = day2::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\data\day2.txt");
    // iprintln!(stim, "Day 2 pt1: {}, Day 1 pt2: {}",r1,r2);

    // let (t1,t2) = day3::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\sample_data\day3.txt");
    // iprintln!(stim, "Test results: t1 {}, t2 {}",t1,t2);
    // // Day 3 has different test data in pt 2 and I'm not set up to handle that properly. So I'll just ignore it unless it's an issue later on
    // // if t1 != 5 || t2 != 0 {
    // if t2 != 196 {
    //     hprintln!("Test failed: T1 {t1} T2 {t2}");
    //     panic!("Test failed, T1: {t1}, T2: {t2}");
    // }
    // hprintln!("Tests passed for day 3");
    // let (r1,r2) = day3::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\data\day3.txt");
    // iprintln!(stim, "Day 3 pt1: {}, Day 3 pt2: {}",r1,r2);

    // let (t1,t2) = day4::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\sample_data\day4.txt");
    // iprintln!(stim, "Test results: t1 {}, t2 {}",t1,t2);
    // // Day 3 has different test data in pt 2 and I'm not set up to handle that properly. So I'll just ignore it unless it's an issue later on
    // // if t1 != 16 || t2 != 16 {
    // if t2 != 16 {
    //     hprintln!("Test failed: T1 {t1} T2 {t2}");
    //     panic!("Test failed, T1: {t1}, T2: {t2}");
    // }
    // hprintln!("Tests passed for day 4");
    // let (r1,r2) = day4::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\data\day4.txt");
    // iprintln!(stim, "Day 4 pt1: {}, Day 4 pt2: {}",r1,r2);

    // let (t1,t2) = day5::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\sample_data\day5.txt");
    // iprintln!(stim, "Test results: t1 {}, t2 {}",t1,t2);
    // if t1 != 4268 || t2 != 35332647 {
    // // if t2 != 16 {
    //     hprintln!("Test failed: T1 {t1} T2 {t2}");
        // panic!("Test failed, T1: {t1}, T2: {t2}");
    // }
    // hprintln!("Tests passed for day 5");
    let (r1,r2) = day5::run(&mut stim,r"C:\Users\Mike_\Documents\Rust\aoc26\data\day5.txt");
    iprintln!(stim, "Day 5 pt1: {}, Day 5 pt2: {}",r1,r2);

    loop {}
}