pub struct Sequence
{
    pub data:Vec<u8>,
}

impl Sequence
{
    pub fn new(s: &str) -> Self
    {
        Self{data : s.as_bytes().to_vec(),}
    }

    pub fn len(&self) -> usize
    {
        self.data.len()
    }

    pub fn get(&self,i : usize ) -> u8
    {
        self.data[i]
    }
}