#![allow(clippy::self_named_constructors)]

use std::{
    fmt::{self, Display},
    ops::*,
};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PSign {
    #[default]
    Pos,
    Neg,
    Plec,
}

impl Neg for PSign {
    type Output = Self;
    fn neg(self) -> Self::Output {
        match self {
            PSign::Pos => PSign::Neg,
            PSign::Neg => PSign::Plec,
            PSign::Plec => PSign::Pos,
        }
    }
}

pub trait POps:
    Copy
    + Add<Self, Output = Self>
    + AddAssign
    + Sub<Self, Output = Self>
    + SubAssign
    + Mul<Self, Output = Self>
    + MulAssign
    + Div<Self, Output = Self>
    + DivAssign
    + PartialOrd
    + Neg<Output = Self>
    + PartialEq
    + PartialOrd
    + fmt::Debug
    + fmt::Display
{
    const ZERO: Self;
    const ONE: Self;
    fn abs(self) -> Self;
    fn floor(self) -> Self;
    fn ceil(self) -> Self;
}
macro_rules! pops_int {
    ($T:ty) => {
        impl POps for $T {
            const ZERO: Self = 0;
            const ONE: Self = 1;
            fn abs(self) -> Self {
                <$T>::abs(self)
            }
            fn floor(self) -> Self {
                self
            }
            fn ceil(self) -> Self {
                self
            }
        }
    };
}
macro_rules! pops_float {
    ($T:ty) => {
        impl POps for $T {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            fn abs(self) -> Self {
                <$T>::abs(self)
            }
            fn floor(self) -> Self {
                <$T>::floor(self)
            }
            fn ceil(self) -> Self {
                <$T>::ceil(self)
            }
        }
    };
}
pops_int!(i8);
pops_int!(i16);
pops_int!(i32);
pops_int!(i64);
pops_int!(i128);
pops_float!(f32);
pops_float!(f64);

#[derive(Clone, Copy, Default)]
pub struct Pon<T> {
    pub sign: PSign,
    pub val: T,
}

pub fn pos<T>(val: T) -> Pon<T> {
    Pon::pos(val)
}
pub fn neg<T>(val: T) -> Pon<T> {
    Pon::neg(val)
}
pub fn plec<T>(val: T) -> Pon<T> {
    Pon::plec(val)
}

impl<T> Pon<T> {
    pub fn new(sign: PSign, val: T) -> Self {
        Pon { sign, val }
    }
    pub fn pos(val: T) -> Self {
        Pon::new(PSign::Pos, val)
    }
    pub fn neg(val: T) -> Self {
        Pon::new(PSign::Neg, val)
    }
    pub fn plec(val: T) -> Self {
        Pon::new(PSign::Plec, val)
    }
}

impl<T: POps> Pon<T> {
    pub fn floor(mut self) -> Self {
        self.val = if self.sign == PSign::Pos {
            self.val.floor()
        } else {
            self.val.ceil()
        };
        self
    }
    pub fn ceil(mut self) -> Self {
        self.val = if self.sign == PSign::Neg {
            self.val.floor()
        } else {
            self.val.ceil()
        };
        self
    }
    pub fn wall(mut self) -> Self {
        self.val = if self.sign == PSign::Plec {
            self.val.floor()
        } else {
            self.val.ceil()
        };
        self
    }
    pub fn abs(mut self) -> Self {
        self.sign = PSign::Pos;
        self
    }
}

macro_rules! from {
    ($T:ty) => {
        impl From<$T> for Pon<$T> {
            fn from(val: $T) -> Self {
                Self::new(
                    if val < <$T as POps>::ZERO {
                        PSign::Neg
                    } else {
                        PSign::Pos
                    },
                    val,
                )
            }
        }
    };
}
from!(i8);
from!(i16);
from!(i32);
from!(i64);
from!(i128);
from!(f32);
from!(f64);

impl<T: POps> Neg for Pon<T> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            sign: -self.sign,
            ..self
        }
    }
}

impl<T: POps> AddAssign for Pon<T> {
    fn add_assign(&mut self, other: Self) {
        if self.sign == other.sign {
            self.val += other.val;
        } else {
            self.sign = if self.val >= other.val {
                self.sign
            } else {
                other.sign
            };
            self.val = (self.val - other.val).abs();
        }
    }
}
impl<T: POps> Add for Pon<T> {
    type Output = Self;
    fn add(mut self, rhs: Self) -> Self::Output {
        self += rhs;
        self
    }
}

impl<T: POps> SubAssign for Pon<T> {
    fn sub_assign(&mut self, other: Self) {
        *self += -other;
    }
}
impl<T: POps> Sub for Pon<T> {
    type Output = Self;
    fn sub(mut self, rhs: Self) -> Self::Output {
        self -= rhs;
        self
    }
}

impl<T: POps> MulAssign for Pon<T> {
    fn mul_assign(&mut self, other: Self) {
        use PSign::*;
        self.sign = match (self.sign, other.sign) {
            (Pos, Pos) => Pos,
            (Pos, Neg) => Neg,
            (Pos, Plec) => Plec,
            (Neg, Pos) => Neg,
            (Neg, Neg) => Plec,
            (Neg, Plec) => Pos,
            (Plec, Pos) => Plec,
            (Plec, Neg) => Pos,
            (Plec, Plec) => Neg,
        };
        self.val *= other.val;
    }
}
impl<T: POps> Mul for Pon<T> {
    type Output = Self;
    fn mul(mut self, rhs: Self) -> Self::Output {
        self *= rhs;
        self
    }
}

impl<T: POps> DivAssign for Pon<T> {
    fn div_assign(&mut self, other: Self) {
        use PSign::*;
        self.sign = match (self.sign, other.sign) {
            (Pos, Pos) => Pos,
            (Pos, Neg) => Plec,
            (Pos, Plec) => Neg,
            (Neg, Pos) => Neg,
            (Neg, Neg) => Pos,
            (Neg, Plec) => Plec,
            (Plec, Pos) => Plec,
            (Plec, Neg) => Neg,
            (Plec, Plec) => Pos,
        };
        self.val /= other.val;
    }
}
impl<T: POps> Div for Pon<T> {
    type Output = Self;
    fn div(mut self, rhs: Self) -> Self::Output {
        self /= rhs;
        self
    }
}

impl<T: POps> RemAssign for Pon<T> {
    fn rem_assign(&mut self, other: Self) {
        *self -= other * (*self / other).floor()
    }
}
impl<T: POps> Rem for Pon<T> {
    type Output = Self;
    fn rem(mut self, rhs: Self) -> Self::Output {
        self %= rhs;
        self
    }
}

/// Pleccation
impl<T: POps> Not for Pon<T> {
    type Output = Self;
    #[allow(double_negations)]
    fn not(self) -> Self::Output {
        --self
    }
}

impl<T: POps> PartialEq for Pon<T> {
    fn eq(&self, other: &Self) -> bool {
        self.sign == other.sign && (self.val == other.val || self.val == T::ZERO)
    }
}
impl<T: POps> Eq for Pon<T> {}

impl fmt::Display for PSign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PSign::Pos => write!(f, "+"),
            PSign::Neg => write!(f, "-"),
            PSign::Plec => write!(f, "!"),
        }
    }
}

impl<T: POps> fmt::Debug for Pon<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.sign)?;
        <T as fmt::Debug>::fmt(&self.val, f)
    }
}

impl<T: POps> fmt::Display for Pon<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.sign)?;
        <T as fmt::Display>::fmt(&self.val, f)
    }
}
