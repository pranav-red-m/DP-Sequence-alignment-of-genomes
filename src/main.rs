use genome_seq::{Sequence,Scoring,local_alignment};

fn main()
{
    let s1 = Sequence::new("ACGTACGT");
    let s2 = Sequence::new("ACGTTACGT");

    let scoring = Scoring{match_score:2,mismatch:-1,gap:-1};

    let res = local_alignment(&s1,&s2,&scoring);
    println!("{}",res.pretty());
}