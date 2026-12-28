//! `GeometryProblem`: why a text is no geometry value, or why a calculation has no exact result.
//!
//! Pattern: Value object – a plain code, compared by value. The code words are the names of the variants.

/// Why a text is no point, extent, box or frame, or why a calculation on them is refused; the first rule it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GeometryProblem {
    /// Not the text form of the kind (the separators are missing, too many or in the wrong place).
    BadForm,
    /// A number is no exact decimal (see `fs-object-decimal-number`), or the text is empty.
    NotANumber,
    /// A width or a height that is zero or below (an extent needs both above zero).
    ExtentNotPositive,
    /// A width or a height below zero (a frame may be flat, never negative).
    FrameNegative,
    /// A box whose second corner lies before the first on either side.
    BoundsInverted,
    /// A flat box cannot be given a width or height it does not have.
    FrameFlat,
    /// A scale whose result is not a finite decimal: it would have to be rounded.
    NotExact,
    /// A result that does not fit the number (more than 64 bit or more than 18 places).
    OutOfRange,
    /// A number beyond the farthest coordinate the rules allow.
    CoordinateTooFar,
    /// A configured limit above its code ceiling: stricter limits are allowed, weaker never.
    LimitAboveCeiling,
}

impl GeometryProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::BadForm => "BadForm",
            Self::NotANumber => "NotANumber",
            Self::ExtentNotPositive => "ExtentNotPositive",
            Self::FrameNegative => "FrameNegative",
            Self::BoundsInverted => "BoundsInverted",
            Self::FrameFlat => "FrameFlat",
            Self::NotExact => "NotExact",
            Self::OutOfRange => "OutOfRange",
            Self::CoordinateTooFar => "CoordinateTooFar",
            Self::LimitAboveCeiling => "LimitAboveCeiling",
        }
    }
}

impl std::fmt::Display for GeometryProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for GeometryProblem {}

impl From<fs_object_decimal_number::ArithmeticProblem> for GeometryProblem {
    fn from(why: fs_object_decimal_number::ArithmeticProblem) -> Self {
        use fs_object_decimal_number::ArithmeticProblem as A;
        match why {
            A::NotExact => Self::NotExact,
            // a zero divisor is a flat box (the only divisor is a side length); everything else is out of range
            A::DivideByZero => Self::FrameFlat,
            _ => Self::OutOfRange,
        }
    }
}
