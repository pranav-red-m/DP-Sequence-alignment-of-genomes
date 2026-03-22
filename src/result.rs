pub struct AlignmentResult
{
    pub score : i32,
    pub aligned_seq1 : String,
    pub aligned_seq2 : String,
}

impl AlignmentResult
{
    pub fn pretty(&self) -> String
    {
        let mut middle = String::new();
        for (a,b) in self.aligned_seq1.chars().zip(self.aligned_seq2.chars())
        {
            if a==b {middle.push('|');}
            else {middle.push(' ');}
        }
        format!
        (
            "Score: {}\n{}\n{}\n{}",
            self.score,
            self.aligned_seq1,
            middle,
            self.aligned_seq2
        )
    }
}