use alloc::{vec::Vec,collections::BTreeMap};
use cortex_m_semihosting::{syscall,hprintln};
use super::{BUF_SIZE};
use cortex_m::{iprintln,peripheral::itm::Stim};

extern crate alloc;

pub fn run(stim: &mut Stim, path: &str) -> (usize,usize) {
    iprintln!(stim,"Day2");
    let data = read_program(path);
    let p1 = pt1(&data,'r');
    let freq = read_program_frequency(path);
    let p2 = pt2(freq,0);
    (p1,p2)
}

fn pt1(data: &Vec<char>, start: char) -> usize {
    let mut res = 0;
    let mut current = char_to_num(start);
    for instr in data {
        let next: i8 = char_to_num(*instr);
        if next > current {
            res += (next - current) as usize;
        } else {
            res += (6 - (current - next)) as usize;
        }
        current = next;
    }
    res
}

fn pt2(mut data: BTreeMap<i8,usize>,start: i8) -> usize {
    let mut res = 0;
    // Get the required next step by going backwards
    let mut current = start;
    while data.len() > 0 {
        let mut next = current;
        'inner: loop {
            if let Some((n,mut count)) = data.remove_entry(&next) {
                // Found a match - subtract 1, add the entry back if necessary, then update current and break
                if next > current {
                    res += (next - current) as usize;
                } else {
                    res += (6 - (current - next)) as usize;
                }
                current = n;
                count -= 1;
                if count > 0 {
                    data.insert(current, count);
                }
                
                break 'inner

            }
            // No match found yet - move the target back one
            next -= 1;
            if next < 0 {
                next = 6 + next;
            }
        }
    }
    res
}

fn char_to_num(c: char) -> i8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown character {c}")
    }
}

fn read_program(path: &str) -> Vec<char> {
    let mut res = Vec::with_capacity(1024);
    let mut read = 0;

    unsafe  {
        let fh = syscall!(OPEN,path.as_ptr(),0,path.len());
        while read < BUF_SIZE {
            let buf: [u8;BUF_SIZE] = [0;BUF_SIZE];
            read = syscall!(READ, fh, buf.as_ptr(), BUF_SIZE);
            for b in buf.iter() {
                match b {
                    &0 => {
                        // EOF
                        break                        
                    },
                    &32 => {
                        // Whitespace - skip
                    }
                     // Regular character
                    _ => res.push(char::from(*b))
                };
            }
        }
        syscall!(CLOSE,fh);
    }
    hprintln!("Finished read");
    res
}

fn read_program_frequency(path: &str) -> BTreeMap<i8,usize> {
    let mut res = BTreeMap::new();
    let mut read = 0;

    unsafe {
        let fh = syscall!(OPEN, path.as_ptr(),0,path.len());
        while read < BUF_SIZE {
            let buf: [u8;BUF_SIZE] = [0;BUF_SIZE];
            read = syscall!(READ,fh,buf.as_ptr(), BUF_SIZE);
            for b in buf.iter() {
                match b {
                    &0 => break,
                    &32 => continue,
                    _ => {
                        let c = char_to_num(char::from(*b));
                        *res.entry(c).or_insert(0) += 1;
                    }
                }
            }
        }
    }
    hprintln!("Finished frequency read");
    res
}