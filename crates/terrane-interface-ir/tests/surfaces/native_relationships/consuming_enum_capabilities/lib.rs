pub enum NE { A, B }

impl NE {
    pub fn code(self) -> u64 {
        match self { Self::A => 1, Self::B => 2 }
    }
}

#[derive(Clone, Copy)]
pub enum CE { A, B }

impl CE {
    pub fn code(self) -> u64 {
        match self { Self::A => 1, Self::B => 2 }
    }
}

#[derive(Clone)]
pub enum CloneEnum { A, B }

impl CloneEnum {
    pub fn code(self) -> u64 {
        match self { Self::A => 1, Self::B => 2 }
    }
}
