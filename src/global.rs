use crate::{Sequence,Scoring, traceback::traceback , result::AlignmentResult};
// This is global alignment of two sequences.
// Also known as needleman-wunsch global alignment algorithm.
// Best used for comparing two similar sequences when they are closely related, take for example DNA of a monkey/chimpanzee and DNA of a human.

// Ive taken a dynamic programming approach.
// Time complexity: O(m*n)
// Space complexity: O(m*n)

pub fn global_alignment(seq1:&Sequence, seq2:&Sequence, scoring:&Scoring) -> AlignmentResult
{
    let m = seq1.len();
    let n = seq2.len();

    let mut score_matrix = vec![vec![0;n+1];m+1];
    let mut trace_matrix = vec![vec![0;n+1];m+1];

    for i in 0..=m
    {
        score_matrix[i][0] = (i as i32) * scoring.gap;
    }

    for j in 0..=n
    {
        score_matrix[0][j] = (j as i32) * scoring.gap;
    }
    for i in 1..=m
    {
        for j in 1..=n
        {
            let diag = score_matrix[i-1][j-1] + scoring.score(seq1.get(i-1),seq2.get(j-1));
            let up = score_matrix[i-1][j] + scoring.gap;
            let left = score_matrix[i][j-1] + scoring.gap;

            let max = diag.max(up).max(left);
            score_matrix[i][j] = max;
            trace_matrix[i][j] = if max == diag {0} else if max == up {1} else {2};
        }
    }
    traceback(seq1,seq2,&trace_matrix,m,n,score_matrix[m][n])
}