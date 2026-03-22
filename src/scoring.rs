pub struct Scoring
{
    pub match_score : i32,
    pub mismatch : i32,
    pub gap : i32,
}

impl Scoring 
{
    pub fn score(&self, a:u8 , b:u8) -> i32
    {
        if a == b{ self.match_score}
        else {self.mismatch}
    }
}