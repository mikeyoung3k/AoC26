use cortex_m_semihosting::{syscall,hprintln};
use super::{BUF_SIZE};
use cortex_m::{iprintln, peripheral::itm::Stim};
use alloc::{vec::Vec,format,collections::BTreeSet};
use core::{ ops::Rem};

extern crate alloc;

pub fn run(stim: &mut Stim, path: &str) -> (usize,usize) {
    let data = read_data(path);
    // hprintln!("Pt1");
    // let p1 = pt1(stim,&data);
    hprintln!("Pt2");
    let p2 = pt2(stim, &data);
    (0,p2)
}

fn pt1(stim: &mut Stim, data: &Vec<Instr>) -> usize {
    let mut res = BTreeSet::new();
    res.insert(0); // No presses
    res.insert(9); // 1 Press
    // Now do all the two presses:
    for instr in data {
        let mut input = Vec::new();
        input.push(9);
        let out = instr.apply(input);
        // iprintln!(stim, "Got {:?}",out);
        if !out.is_empty() {
            res.insert(vec_to_num(&out));
        }
        for instr2 in data {
            // iprintln!(stim,"Checking second instruction {:?}",instr2);
            let out2 = out.clone();
            let out2 = instr2.apply(out2);
            if !out2.is_empty() {
                res.insert(vec_to_num(&out2));
            }
        }
    }

    for instr in data {
        let mut input = Vec::new();
        input.push(2);
        let out = instr.apply(input);
        // iprintln!(stim, "Got {:?}",out);
        if !out.is_empty() {
            res.insert(vec_to_num(&out));
        }
        for instr2 in data {
            // iprintln!(stim,"Checking second instruction {:?}",instr2);
            let out2 = out.clone();
            let out2 = instr2.apply(out2);
            if !out2.is_empty() {
                res.insert(vec_to_num(&out2));
            }
        }
    }

    for instr in data {
        let mut input = Vec::new();
        input.push(3);
        let out = instr.apply(input);
        // iprintln!(stim, "Got {:?}",out);
        if !out.is_empty() {
            res.insert(vec_to_num(&out));
        }
        for instr2 in data {
            // iprintln!(stim,"Checking second instruction {:?}",instr2);
            let out2 = out.clone();
            let out2 = instr2.apply(out2);
            if !out2.is_empty() {
                res.insert(vec_to_num(&out2));
            }
        }
    }

    res.into_iter().map(|d| d as usize).sum()
}

fn pt2(stim: &mut Stim, data: &Vec<Instr>) -> usize {
    let mut res = Vec::with_capacity(10000);
    res.push(0); // No presses
    res.push(2); // 1 Press
    res.push(3); // 1 Press
    res.push(9); // 1 Press
    let mut new_set = res.clone();
    new_set.reserve(4496); // total capacity 4,500

    let new_set_heap_addr: &[u16] = &new_set;
    let new_set_stk: &Vec<u16> = &new_set;
    let mut result_set = Vec::with_capacity(4500);

    let mut pre_setlen = res.len()-1;
    let mut post_setlen = res.len();
    let mut count = 1;
    while post_setlen != pre_setlen {
        pre_setlen = res.len();
        for start in new_set.iter() {
            apply_operations(stim, &num_to_vec(*start), data,&res,&mut result_set);
        }
        res.extend_from_slice(&result_set);
        new_set.clear();
        new_set.extend_from_slice(&result_set);
        result_set.clear();
        post_setlen = res.len();
        count += 1;
    }
    
    res.into_iter().map(|d| d as usize).sum()
}

fn apply_operations(stim: &mut Stim,input: &Vec<u8>, operations: &Vec<Instr>,res_set: &Vec<u16>, new_set: &mut Vec<u16>) {
    for operation in operations{
        // iprintln!(stim,"Applying operation: {:?} to input {:?}",operation, input);
        let in2 = input.clone();
        // iprintln!(stim,"Beginning operation");
        let out = operation.apply(in2);
        // iprintln!(stim,"Operation successful");
        if out.len() < 5 && !out.is_empty() {
            // iprintln!(stim,"Not over length");
            let r = vec_to_num(&out);
            // iprintln!(stim,"converted to vec");
            if !res_set.contains(&r) && !new_set.contains(&r) {
                // iprintln!(stim,"inserting");
                // iprintln!(stim,"new_set has capacity of {} and length {}. Res has length {}",new_set.capacity(),new_set.len(),res_set.len());
                new_set.push(r);
                // iprintln!(stim,"Inserted");
            }
        }
    }
}

fn vec_to_num(v: &Vec<u8>) -> u16 {
    let mut mult= 1;
    // hprintln!("Vec2Num of {:?}",v);
    v.iter().rev().map(|d|{
        let n = *d as u16 * mult;
        mult *=10;
        n
    }).sum()
}

fn num_to_vec(mut d: u16) -> Vec<u8> {
    // hprintln!("Num2Vec of {}",d);
    let mut res = Vec::new();
    while d != 0 {
        if res.len() >3 {
            return Vec::new();
        }
        res.push(d.rem(10) as u8);
        // hprintln!("Pushed to res {:?}",res);
        d /= 10;   
    }
    res.reverse();
    res
}

fn num_to_vec_usize(mut d: usize) -> Vec<u8> {
    // hprintln!("Num2Vec of {}",d);
    let mut res = Vec::new();
    while d != 0 {
        res.push(d.rem(10) as u8);
        // hprintln!("Pushed to res {:?}",res);
        d /= 10;   
    }
    res.reverse();
    res
}

fn read_data(path: &str) -> Vec<Instr> {
    let mut read = 0;

    let mut res = Vec::new();
    let mut temp = Vec::new();
    let mut temp_op = Instr::None;
    unsafe {
        let fh = syscall!(OPEN, path.as_ptr(), 0, path.len());
        'outer: while read < BUF_SIZE {
            let buf: [u8;BUF_SIZE] = [0;BUF_SIZE];
            read = syscall!(READ,fh,buf.as_ptr(),BUF_SIZE);
            for b in buf.iter() {
                match b {
                    &0 => break 'outer, // EOF
                    &32 => {}, // Whitespace
                    b'[' => {temp_op = Instr::None; temp = Vec::new()}, //I think technically nothing needs to be done here but reset everything anyway
                    b'o' => res.push(Instr::OCT), // this uniquely identifies Octal
                    b'b' => res.push(Instr::BKSP), // This uniquely identifies BKSP
                    b'*' => temp_op = Instr::Mult(0),
                    b'/' => temp_op = Instr::Div(0),
                    b'-' => temp_op = Instr::Repl((0,0)), // This uniquely identifies replace
                    b'>' | b'k' | b's'| b'p' | b'c' | b't' => {}, // Do nothing
                    b']' => {
                        match temp_op {
                            Instr::None => {
                                if !temp.is_empty() {
                                    res.push(Instr::Num(temp.pop().expect("No value in temp")));
                                }
                                temp = Vec::new();
                            },
                            Instr::Mult(_) => {
                                if !temp.is_empty() {
                                    res.push(Instr::Mult(temp.pop().expect("No value in temp")));
                                }
                                temp = Vec::new();
                            },
                            Instr::Div(_) => {
                                if !temp.is_empty() {
                                    res.push(Instr::Div(temp.pop().expect("No value in temp")));
                                }
                            },
                            Instr::Repl(_) => {
                                let second = temp.pop().expect("Should have a value");
                                let first = temp.pop().expect("Should have a second value");
                                res.push(Instr::Repl((first,second)));
                            },
                            _ => {}
                        }
                        temp_op = Instr::None;
                    }, // Pop everything into place
                    _ => {temp.push(char::from(*b).to_digit(10).expect("Not a valid digit") as u8)} //What remains should be a digit
                }
            }
        }
        syscall!(CLOSE,fh);
    }
    res
}

#[derive(Debug)]
enum Instr {
    Num(u8),
    Mult(u8),
    Div(u8),
    Repl((u8,u8)),
    OCT,
    BKSP,
    None
}

impl Instr{
    fn apply(&self, val: Vec<u8>) -> Vec<u8> {
        let mut res = val;
        match self {
            Instr::Num(x) => res.push(*x),
            Instr::Mult(x) => {
                // let mut num = vec_to_num(&res);
                // hprintln!("In mult, made vec {:?} a num {:?}",res,num);
                // num *= x;
                // hprintln!("Multiplied by x to get {:?}",num);
                // res = num_to_vec(num);
                // hprintln!("Converted back to vec of: {:?}",res);
                // hprintln!("Begin mult");
                res = num_to_vec_usize(vec_to_num(&res) as usize * *x as usize);
                // hprintln!("End mult");
            },
            Instr::Div(x) => {
                // hprintln!("Begin div");
                res = num_to_vec(vec_to_num(&res)/ *x as u16);
                // hprintln!("End div");
            },
            Instr::Repl((from,to)) => {
                // hprintln!("Begin Repl");
                res = res.into_iter().map(|x| {
                    if x == *from {
                        *to 
                    } else {
                        x
                    }
                }).collect();
                // hprintln!("End Repl");
            },
            Instr::OCT => {
                // hprintln!("Begin Oct");
                let dec10 = vec_to_num(&res);
                let oct = format!("{dec10:o}");
                if oct.len() > 4{
                    res = Vec::new();
                } else {
                    res = oct.chars().into_iter()
                    .map(|ch| {
                        ch.to_digit(10).expect("Bad digit") as u8
                    })
                    .collect();
            }
            // hprintln!("End Oct");
            },
            Instr::BKSP => {let _ = res.pop();},
            Instr::None => panic!("oh no"),
        }
        res
    }
}