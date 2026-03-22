use crate::*;

fn scoring() -> Scoring {
    Scoring { match_score: 2, mismatch: -1, gap: -1 }
}

#[test]
fn perfect_match()
{
    let r = local_alignment(&Sequence::new("ACGT"), &Sequence::new("ACGT"), &scoring());
    assert_eq!(r.score, 8);
}

#[test]
fn no_similarity() 
{
    let r = local_alignment(&Sequence::new("AAAA"), &Sequence::new("TTTT"), &scoring());
    assert_eq!(r.score, 0);
}

#[test]
fn subsequence_match() 
{
    let r = local_alignment(&Sequence::new("GGACGTGG"), &Sequence::new("ACGT"), &scoring());
    assert!(r.score > 0);
}

#[test]
fn gap_handling() 
{
    let r = local_alignment(&Sequence::new("ACGT"), &Sequence::new("ACGGT"), &scoring());
    assert!(r.aligned_seq1.contains('-') || r.aligned_seq2.contains('-'));
}

#[test]
fn alignment_lengths_equal() 
{
    let r = local_alignment(&Sequence::new("ACGT"), &Sequence::new("ACGGT"), &scoring());
    assert_eq!(r.aligned_seq1.len(), r.aligned_seq2.len());
}

#[test]
fn global_score() 
{
    let r = global_alignment(&Sequence::new("AAAA"), &Sequence::new("AA"), &scoring());
    assert_eq!(r.score, 2);
}

#[test]
fn empty_sequence() 
{
    let r = global_alignment(&Sequence::new(""), &Sequence::new("ACGT"), &scoring());
    assert!(r.score <= 0);
}