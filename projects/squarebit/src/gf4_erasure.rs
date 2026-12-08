//! A fixed `(4,2)` linear erasure code over `GF(4)`.

use crate::{
    rref_gf4, rref_packed_gf4, rref_squaregrid_gf4, Gf4, Gf4EliminationBackend,
    Gf4EliminationOutcome, Gf4Matrix,
};
use std::error::Error;
use std::fmt;

/// Successful reconstruction of a two-symbol message and four-symbol codeword.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Gf4Erasure42Outcome {
    /// Recovered message symbols `(m0,m1)`.
    pub message: [Gf4; 2],
    /// Reconstructed complete codeword.
    pub codeword: [Gf4; 4],
    /// First two survivor indices used as recovery equations.
    pub used_survivors: [usize; 2],
    /// Canonical augmented-matrix elimination result and trace.
    pub elimination: Gf4EliminationOutcome<3, 2>,
}

/// Returns the fixed `4 x 2` generator matrix.
#[must_use]
pub const fn gf4_erasure_42_generator() -> Gf4Matrix<2, 4> {
    Gf4Matrix::from_validated([
        [Gf4::ONE, Gf4::ZERO],
        [Gf4::ZERO, Gf4::ONE],
        [Gf4::ONE, Gf4::ONE],
        [Gf4::ONE, Gf4::ALPHA],
    ])
}

/// Encodes two message symbols into four code symbols.
#[must_use]
pub fn encode_gf4_erasure_42(message: [Gf4; 2]) -> [Gf4; 4] {
    gf4_erasure_42_generator().multiply_vector(message)
}

/// Recovers a two-symbol message from any two correct codeword survivors.
///
/// Extra supplied symbols are checked against the reconstructed codeword.
///
/// # Errors
///
/// Returns an error when fewer than two symbols survive, the selected generator
/// equations violate their rank invariant, or supplied survivors are mutually
/// inconsistent.
pub fn recover_gf4_erasure_42(
    received: [Option<Gf4>; 4],
    backend: Gf4EliminationBackend,
) -> Result<Gf4Erasure42Outcome, Gf4Erasure42Error> {
    let survivors: Vec<usize> = received
        .iter()
        .enumerate()
        .filter_map(|(index, value)| value.map(|_| index))
        .collect();
    if survivors.len() < 2 {
        return Err(Gf4Erasure42Error::InsufficientSurvivors {
            found: survivors.len(),
            required: 2,
        });
    }
    let used_survivors = [survivors[0], survivors[1]];
    let generator = gf4_erasure_42_generator();
    let augmented = Gf4Matrix::from_validated(used_survivors.map(|index| {
        [
            generator.entries()[index][0],
            generator.entries()[index][1],
            received[index].unwrap_or(Gf4::ZERO),
        ]
    }));

    let elimination = eliminate_augmented(augmented, backend)?;
    if elimination.rank != 2 || elimination.pivot_columns.as_slice() != [0, 1] {
        return Err(Gf4Erasure42Error::GeneratorRankInvariant {
            survivors: used_survivors,
        });
    }
    let message = [
        elimination.rref.entries()[0][2],
        elimination.rref.entries()[1][2],
    ];
    let codeword = encode_gf4_erasure_42(message);

    for (index, observed) in received.into_iter().enumerate() {
        if let Some(observed) = observed {
            let expected = codeword[index];
            if observed != expected {
                return Err(Gf4Erasure42Error::InconsistentSurvivor {
                    index,
                    observed,
                    expected,
                });
            }
        }
    }

    Ok(Gf4Erasure42Outcome {
        message,
        codeword,
        used_survivors,
        elimination,
    })
}

fn eliminate_augmented(
    augmented: Gf4Matrix<3, 2>,
    backend: Gf4EliminationBackend,
) -> Result<Gf4EliminationOutcome<3, 2>, Gf4Erasure42Error> {
    match backend {
        Gf4EliminationBackend::TypedField => Ok(rref_gf4(&augmented)),
        Gf4EliminationBackend::PackedLut => {
            let packed = augmented.entries().map(|row| row.map(Gf4::value));
            rref_packed_gf4(packed).map_err(|_| Gf4Erasure42Error::BackendInvariant)
        }
        Gf4EliminationBackend::XyCoefficient => augmented
            .to_square_grid()
            .map(rref_squaregrid_gf4)
            .map_err(|_| Gf4Erasure42Error::BackendInvariant),
    }
}

/// Erasure recovery failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gf4Erasure42Error {
    /// Fewer than two code symbols survived.
    InsufficientSurvivors { found: usize, required: usize },
    /// Supplied survivors disagree with the reconstructed codeword.
    InconsistentSurvivor {
        index: usize,
        observed: Gf4,
        expected: Gf4,
    },
    /// A selected generator-row pair unexpectedly failed to span the message.
    GeneratorRankInvariant { survivors: [usize; 2] },
    /// A validated fixed-size backend conversion unexpectedly failed.
    BackendInvariant,
}

impl fmt::Display for Gf4Erasure42Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InsufficientSurvivors { found, required } => write!(
                formatter,
                "GF(4) erasure recovery needs {required} survivors; found {found}"
            ),
            Self::InconsistentSurvivor {
                index,
                observed,
                expected,
            } => write!(
                formatter,
                "survivor {index} is {observed}, but reconstructed codeword requires {expected}"
            ),
            Self::GeneratorRankInvariant { survivors } => write!(
                formatter,
                "generator rows {} and {} did not span the two-symbol message",
                survivors[0], survivors[1]
            ),
            Self::BackendInvariant => {
                formatter.write_str("validated GF(4) erasure backend conversion failed")
            }
        }
    }
}

impl Error for Gf4Erasure42Error {}
