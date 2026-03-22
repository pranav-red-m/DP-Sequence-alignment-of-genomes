use crate::{Sequence,result::AlignmentResult};

pub fn traceback
(
    a:&Sequence,    
    b:&Sequence,
    dir:&Vec<Vec<i32>>,
    mut i:usize,
    mut j:usize,
    score:i32,
) -> AlignmentResult //Traceback input and output types

{
    let mut aligned_a = String::new();
    let mut aligned_b = String::new();

    while i>0 && j>0
    {
        match dir[i][j]
        {
        0 =>
        { 
            aligned_a.push(a.get(i-1) as char);
            aligned_b.push(b.get(j-1) as char);
            i-=1;
            j-=1;
        }

        1 =>
        {
            aligned_a.push(a.get(i-1)as char);
            aligned_b.push('-');
            i-=1;
        }

        2 =>
        {
            aligned_a.push('-');
            aligned_b.push(a.get(i-1)as char);
            j-=1;
        }
        _ => break,
        }
    }
    AlignmentResult
    {
        score,
        aligned_seq1: aligned_a.chars().rev().collect(),
        aligned_seq2: aligned_b.chars().rev().collect(),
    }
}