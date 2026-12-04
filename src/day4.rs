use cortex_m_semihosting::{syscall,hprintln};
use super::{BUF_SIZE};
use cortex_m::{iprintln,peripheral::itm::Stim};
use alloc::vec::Vec;

extern crate alloc;

type Line = Vec<char>;

pub fn run(stim: &mut Stim, path: &str) -> (usize,usize) {
    let p1 = pt1(stim,path);
    let p2 = pt2(stim, path);
    (p1,p2)
}

fn pt1(stim: &mut Stim,path: &str) -> usize {
    read_data(path)
}

fn pt2(stim: &mut Stim, path: &str) -> usize {
    min_instr_u8(&read_data_glob(path))
}

fn min_instr(line: &Line) -> usize {
    let mut min_len = 1;
    loop {
        let mut pattern = line[..min_len].to_vec();
        if line.chunks(min_len)
        .skip(1) // First one is the pattern so we don't need it
        .all(|test| slices_match(&mut pattern, test)) {
            return min_len
        }

        min_len += 1;
        if min_len == line.len() {
            return line.len()
        }

    }
}

fn min_instr_u8(line: &[u8]) -> usize {
    // hprintln!("Checking line {:?}",line);
    let mut min_len = 1;
    loop {
        let mut pattern = line[..min_len].to_vec();
        if line.chunks(min_len)
        .skip(1) // First one is the pattern so we don't need it
        .all(|test| slices_match_u8(&mut pattern, test)) {
            return min_len
        }

        min_len += 1;
        if min_len == line.len() {
            return line.len()
        }

    }
}

fn slices_match(a: &mut [char], b:&[char]) -> bool {
    a.iter_mut().zip(b).all(|(a_i,b_i)| {
        if *a_i == '?' {
            // Set it to whatever you find in the first pattern
            // Mutable iterator so when the next chunk gets checked, it'll see no question marks here
            *a_i = *b_i;
        }
        a_i == b_i || *b_i == '?'
    })
}

fn slices_match_u8(a: &mut [u8], b:&[u8]) -> bool {
    a.iter_mut().zip(b).all(|(a_i,b_i)| {
        if *a_i == b'?' {
            // Set it to whatever you find in the first pattern
            // Mutable iterator so when the next chunk gets checked, it'll see no question marks here
            *a_i = *b_i;
        }
        a_i == b_i || *b_i == b'?'
    })
}

fn read_data(path: &str) -> usize {
    let mut read = 0;
    let mut res = 0;
    let mut line_buf = Vec::new();

    unsafe {
        let fh = syscall!(OPEN,path.as_ptr(), 0, path.len());
        while read < BUF_SIZE {
            let buf: [u8;BUF_SIZE] = [0;BUF_SIZE];
            read = syscall!(READ,fh,buf.as_ptr(), BUF_SIZE);
            for b in buf.iter() {
                match b {
                    &0 => break, // EOF
                    &32 => {}, // whitespace - skip
                    b'\n' => {
                        res += min_instr(&line_buf);
                        line_buf = Vec::new();
                    },
                    _ => line_buf.push(char::from(*b)),
                }
            }
        }
        res += min_instr(&line_buf);
        syscall!(CLOSE,fh);
    }

    res
}

fn read_data_glob(path: &str) -> Vec<u8> {
    // Chars take up 4 bytes and the whole file won't fit in memory. Approx. 28,000 characters in the real data
    // and only 40 kB of heap
    // U8 will fit and no data goes outside that
    let mut read = 0;
    let mut res: Vec<u8> = Vec::with_capacity(32000);
    
    unsafe {
        let fh = syscall!(OPEN,path.as_ptr(),0,path.len());
        while read < BUF_SIZE {
            let buf: [u8;BUF_SIZE] = [0;BUF_SIZE];
            read = syscall!(READ,fh,buf.as_ptr(),BUF_SIZE);
            for b in buf.iter() {
                match b {
                    &0 => break, // EOF
                    &32 => {}, // Whitespace
                    b'\n' => {}, // Ignore newlines
                    _ => res.push(*b),
                }
            }
        }
        syscall!(CLOSE,fh);
    }
    res
}