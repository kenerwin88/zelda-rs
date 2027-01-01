//! Drawing behavior for the three dungeon room object encodings.

use super::*;

#[path = "objects/definitions.rs"]
mod definitions;
use definitions::{ExtendedObject, FixedObject, SizedObject};

#[path = "objects/extended.rs"]
mod extended;
#[path = "objects/fixed.rs"]
mod fixed;
#[path = "objects/sized.rs"]
mod sized;

#[cfg(test)]
#[path = "objects/review.rs"]
mod review;
