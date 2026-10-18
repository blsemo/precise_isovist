use std::{error::Error, fmt};

use crate::rays::conversions::ConversionError;

#[derive(Debug, PartialEq)]
pub enum GeometryError {
    TooFarApartToMerge,
    ConversionError { what: String },
}

impl fmt::Display for GeometryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GeometryError::TooFarApartToMerge => {
                write!(f, "Points are too far apart to be merged!")
            }
            GeometryError::ConversionError { what } => {
                write!(f, "Conversion failed {what}")
            }
        }
    }
}

impl Error for GeometryError {}
