use alloc::{vec::Vec,collections::{BTreeSet,BTreeMap}};
use cortex_m_semihosting::{syscall,hprintln};
use super::{BUF_SIZE};
use cortex_m::{iprintln,peripheral::itm::Stim};

extern crate alloc;

pub fn run(stim: &mut Stim, path: &str) -> (usize,usize) {
    iprintln!(stim,"Day3");
    let data = read_data(path);
    // iprintln!(stim,"Data: {:?}",data);
    let p1 = pt1(stim,&data);
    let p2 = pt2(stim, data);
    (p1,p2)
}

fn pt1(stim: &mut Stim,data: &BTreeMap<u16,BTreeSet<u16>>) -> usize {
    // Make a map of tree locations - Keys are row indices and values are a set of all trees in the row
    // Set instead of vec for look up time
    // Go through each and check the corner locations looking down and right (otherwise it'll double count)
    // Is there a faster way?
    let mut res = 0;
    // iprintln!(stim,"Number of rows to check: {}", data.len());
    for (row,line) in data.iter() {
        if line.is_empty() {
            // iprintln!(stim,"Skipping empty row {}",row);
            continue
        }
        // iprintln!(stim,"Checking row: {}",row);
        for start_col in line.range(0..*line.last().expect("No last value")) {
            // Can't have a square starting at the last point so don't take it
            //Top left coords are (row,start_col)
            // iprintln!(stim,"Starting at point {},{}",row,start_col);
            for top_right in line.range(start_col+1..) {
                // iprintln!(stim,"Found a possible TR corner: {}",top_right);
                let size = top_right-start_col;
                // hprintln!("Possible square with sides: {size}");
                // iprintln!(stim,"Looking for values in row {} with columns {} and {}",row+size,start_col,top_right);
                if let Some(bottom_line) = data.get(&(row+size)) {
                    if bottom_line.contains(start_col) && bottom_line.contains(top_right) {
                        // hprintln!("Found square starting at {:?} with side length {:?}",(row,start_col),size);
                        res += 1;
                    }
                }
                
            }
        }
        // iprintln!(stim,"Finished row {}",row);
    }
    hprintln!("Exiting");
    res
}

fn pt2(stim: &mut Stim, data: BTreeMap<u16,BTreeSet<u16>>) -> usize {
    // Each square can only be angled by as much as its distance from the left edge (assuming still checking for squares primarily below the starting point)
    // This will reduce the search space a bit
    // Maintain the same process, but instead of only looking to the right for a TR point, also look down + right
    // Only look down by as many spaces as the origin is from the left border
    let mut res = 0;

    for (tl_row,line) in data.iter() {
        if line.is_empty() {continue}

        iprintln!(stim,"Starting row {}",tl_row);
        // hprintln!("Line is {:?}",line);

        for tl_col in line {
            // Now iterating over each possible starting location in this line
            // Always looking right/down-right for the next point
            // hprintln!("Finding points starting at point {}, {}",tl_row,tl_col);
            let lowest_top_right = tl_row + tl_col; // Down is positive, Right is positive
            let poss_lines = data.range(tl_row..=&lowest_top_right);
            for (tr_row, line) in poss_lines {
                // hprintln!("Checking row {} with line {:?}",tr_row,line);
                // Iterate over each line checking for possible points as before, but now have
                // 2 values for size, x and y
                for tr_col in line.range(tl_col+1..) {
                    let horz = tr_col - tl_col;
                    let vert = tr_row - tl_row;
                    let br_row = tr_row+horz;
                    let br_col = tr_col - vert;
                    let bl_row = tl_row + horz;
                    let bl_col = tl_col - vert;

                    // hprintln!("For point {},{} the corresponding points should be",tl_row,tl_col);
                    // hprintln!("{},{}",tr_row,tr_col);
                    // hprintln!("{},{}",br_row,br_col);
                    // hprintln!("{},{}",bl_row,bl_col);

                    let br_exist = if let Some(r) = data.get(&br_row) {
                        r.contains(&br_col)
                    } else {
                        false
                    };

                    // hprintln!("BR exists? {}",br_exist);
                    let bl_exist = if let Some(r) = data.get(&bl_row) {
                        r.contains(&bl_col)
                    } else {
                        false
                    };
                    
                    // hprintln!("BL exists? {}",bl_exist);
                    if br_exist && bl_exist {
                        res += 1;
                    }
                }
            }
        }
    }
    res
}

fn read_data(path: &str) -> BTreeMap<u16,BTreeSet<u16>> {
    let mut res = BTreeMap::new();
    let mut line_set = BTreeSet::new();
    let mut read = 0;

    let mut row_idx = 0;
    let mut col_idx = 0;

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
                    },
                    b'#' => {
                        // Tree - put into set
                        line_set.insert(col_idx);
                        col_idx += 1;
                    },
                    b'.' => {
                        // Ground - continue
                        col_idx += 1;
                    },
                    b'\n' => {
                        // New line - push line_set, create anew
                        res.insert(row_idx,line_set);
                        line_set = BTreeSet::new();
                        row_idx += 1;
                        col_idx = 0;
                    },
                    _ => {
                        // Regular character
                        hprintln!("Unknown character!");
                        panic!("Unknown character");
                    }
                };
            }
        }
        res.insert(row_idx,line_set);
        syscall!(CLOSE,fh);
    }
    hprintln!("Finished read");
    res
}