use std::fmt::{self, Display, Formatter};

pub enum NE { A, B }

impl NE {
    pub fn code(self) -> u64 {
        match self { Self::A => 1, Self::B => 2 }
    }
}

impl PartialEq<u8> for NE {
    fn eq(&self, other: &u8) -> bool { matches!(self, Self::A) && *other == 1 }
}

#[derive(Clone, PartialEq)]
pub enum Conditional<T> { Value(T) }

impl<T> Display for Conditional<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self::Value(value) = self;
        Display::fmt(value, f)
    }
}

pub enum Specialized<T> { Value(T) }

impl Display for Specialized<u8> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self::Value(value) = self;
        Display::fmt(value, f)
    }
}

pub enum Uniform<T> { Value(T) }

impl<U> PartialEq<Uniform<U>> for Uniform<U> {
    fn eq(&self, _: &Uniform<U>) -> bool { true }
}

impl<U> Display for Uniform<U> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { f.write_str("uniform") }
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
