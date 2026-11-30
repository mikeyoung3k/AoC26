use cortex_m_semihosting::syscall;

use cortex_m::{asm,iprintln, Peripherals};

extern crate alloc;
use alloc::vec::Vec;



pub fn run(stim: &mut cortex_m::peripheral::itm::Stim,path: &str) {
    iprintln!(stim, "starting day 1");
    let data = super::read_from_system(path, 128);
    for line in data.iter(){
        iprintln!(stim, "Vec: {:?}",line);
    }
}