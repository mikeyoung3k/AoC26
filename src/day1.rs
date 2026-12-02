use cortex_m_semihosting::{syscall,hprintln};

use cortex_m::{iprintln,peripheral::itm::Stim};

extern crate alloc;
use alloc::{vec::Vec,collections::BTreeMap};

use super::{BUF_SIZE};

type Line = Vec<u8>;

pub fn run(stim: &mut Stim,path: &str) -> (usize,usize) {
    // iprintln!(stim, "starting day 1");
    let data = read_frequencies_from_system(path, 8);
    let r1 = pt1(&data);
    let r2 = pt2(&data);
    (r1,r2)
}

fn pt1(frequency_data: &BTreeMap<usize,usize>) -> usize {
    hprintln!("Got parsed data");

    let mut sorted = frequency_data.iter().collect::<Vec<(&usize,&usize)>>();
    sorted.sort_by(|a,b| a.1.cmp(&b.1));
    // hprintln!("Sorted data: {:?}",sorted);
    sorted.pop().unwrap().0 * sorted.pop().unwrap().0 * sorted.pop().unwrap().0
    
}

fn pt2(frequency_data: &BTreeMap<usize,usize>) -> usize {
    let mut sorted = frequency_data.iter().collect::<Vec<(&usize,&usize)>>();
    sorted.sort_by(|a,b| a.1.cmp(&b.1));
    // hprintln!("Sorted data: {:?}",sorted);
    sorted.get(0).unwrap().0 * sorted.get(1).unwrap().0 * sorted.get(2).unwrap().0
}

fn parse_data(raw_data:&Vec<Line>) -> Vec<usize> {
    hprintln!("Parsing data");
    raw_data.iter()
    .filter(|v| !v.is_empty())
    .map(|l| {
        let mut r = 0;
        for c in l {
            let n = char::from(*c).to_digit(10).expect("Failed to get a number back");
            r *= 10;
            r += n;
        }
        r as usize
    })
    .collect()
}

fn read_frequencies_from_system(path: &str,capacity:usize) -> BTreeMap<usize,usize> {
    let mut read = 0;
    let mut res = BTreeMap::new();
    let mut line_buffer: Line = Vec::with_capacity(capacity);

    hprintln!("Initialized vec of capacity {}",capacity);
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
                            // Parse the value and push it into the frequencies map
                            let r = parse_u8_to_num(&line_buffer);
                            *res.entry(r).or_insert(0) += 1;
                            line_buffer = Vec::with_capacity(capacity);
                        }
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
            let r = parse_u8_to_num(&line_buffer);
            *res.entry(r).or_insert(0) += 1;
        }
        syscall!(CLOSE,fh);
    }
    hprintln!("Finished read");
    res
}

fn parse_u8_to_num(bytes: &[u8]) -> usize {
    let mut r = 0;
        for c in bytes {
            let n = char::from(*c).to_digit(10).expect("Failed to get a digit");
            r *= 10;
            r += n;
        }
    r as usize
}