use crate::{Sequence,Scoring,traceback::traceback,result::AlignmentResult};
// This is local alignment algorithm, also known as smith-waterman alignment algorithm.
// This alignment algorithm is best used for when two sequences dont align very well globally/dont have many similar strands.
// One way to think of this is using it to compare the sequencing between the DNA of a human and the DNA of a fruitfly.
// Note : Unlike Global Local starts at max value.

// The algorithm ive used is a dynamic programming approach.
// It finds the best subsequence between two strings a and b.
// Time complexity: O(m*n)
// Space complexity: O(m*n)

pub fn local_alignment(seq1:&Sequence,seq2:&Sequence,scoring:&Scoring) -> AlignmentResult
{
    const DIAG: i32 = 0;
    const UP: i32 = 1;
    const LEFT: i32 = 2;
    const STOP: i32 = 3; 
    
    let m = seq1.len();
    let n = seq2.len();
    
    let mut score_matrix = vec![vec![0;n+1];m+1];
    let mut trace_matrix = vec![vec![0;n+1];m+1];

    let mut max_score = 0;
    let mut max_pos = (0,0);
    for i in 1..=m
    {
        for j in 1..=n
        {
            let diag = score_matrix[i-1][j-1] + scoring.score(seq1.get(i-1),seq2.get(j-1));
            let up = score_matrix[i-1][j] + scoring.gap;
            let left = score_matrix[i][j-1] + scoring.gap;

            let val = [0,diag,up,left].into_iter().max().unwrap();
            score_matrix[i][j] = val;

            if val==0 {trace_matrix[i][j] = STOP;}
            else if val==diag {trace_matrix[i][j] = DIAG;}
            else if val==up {trace_matrix[i][j] = UP;}
            else {trace_matrix[i][j] = LEFT;} 
            
            if val > max_score
            {
                max_score=val;
                max_pos = (i,j);
            }
        }
    }
    traceback(seq1,seq2,&trace_matrix,max_pos.0,max_pos.1,max_score)
}