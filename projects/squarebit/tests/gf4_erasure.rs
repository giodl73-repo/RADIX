use squarebit::{
    encode_gf4_erasure_42, gf4_erasure_42_generator, recover_gf4_erasure_42, rref_gf4, Gf4,
    Gf4EliminationBackend, Gf4Erasure42Error, Gf4Matrix,
};

const BACKENDS: [Gf4EliminationBackend; 3] = [
    Gf4EliminationBackend::TypedField,
    Gf4EliminationBackend::PackedLut,
    Gf4EliminationBackend::XyCoefficient,
];

#[test]
fn encoding_matches_the_four_defining_equations() {
    for first in Gf4::ELEMENTS {
        for second in Gf4::ELEMENTS {
            assert_eq!(
                encode_gf4_erasure_42([first, second]),
                [first, second, first + second, first + Gf4::ALPHA * second,]
            );
        }
    }
}

#[test]
fn every_generator_row_pair_has_rank_two() {
    let generator = gf4_erasure_42_generator();
    for first in 0..4 {
        for second in first + 1..4 {
            let pair =
                Gf4Matrix::new([generator.entries()[first], generator.entries()[second]]).unwrap();
            let result = rref_gf4(&pair);
            assert_eq!(result.rank, 2, "rows {first},{second}");
            assert_eq!(result.pivot_columns, [0, 1]);
        }
    }
}

#[test]
fn all_messages_masks_and_backends_recover_or_fail_as_specified() {
    for first in Gf4::ELEMENTS {
        for second in Gf4::ELEMENTS {
            let message = [first, second];
            let codeword = encode_gf4_erasure_42(message);
            for survivor_mask in 0_u8..16 {
                let received = make_received(codeword, survivor_mask);
                let survivor_count = survivor_mask.count_ones() as usize;
                for backend in BACKENDS {
                    let result = recover_gf4_erasure_42(received, backend);
                    if survivor_count < 2 {
                        assert_eq!(
                            result,
                            Err(Gf4Erasure42Error::InsufficientSurvivors {
                                found: survivor_count,
                                required: 2,
                            })
                        );
                    } else {
                        let result = result.unwrap();
                        assert_eq!(result.message, message);
                        assert_eq!(result.codeword, codeword);
                        assert_eq!(result.elimination.backend, backend);
                        assert_eq!(result.used_survivors, first_two_indices(survivor_mask));
                    }
                }
            }
        }
    }
}

#[test]
fn all_single_symbol_corruptions_are_detected_with_complete_codewords() {
    for first in Gf4::ELEMENTS {
        for second in Gf4::ELEMENTS {
            let codeword = encode_gf4_erasure_42([first, second]);
            for corrupted_index in 0..4 {
                for replacement in Gf4::ELEMENTS {
                    if replacement == codeword[corrupted_index] {
                        continue;
                    }
                    let mut received = codeword.map(Some);
                    received[corrupted_index] = Some(replacement);
                    for backend in BACKENDS {
                        assert!(matches!(
                            recover_gf4_erasure_42(received, backend),
                            Err(Gf4Erasure42Error::InconsistentSurvivor { .. })
                        ));
                    }
                }
            }
        }
    }
}

#[test]
fn extra_survivor_inconsistency_reports_the_first_mismatch() {
    let codeword = encode_gf4_erasure_42([Gf4::ALPHA, Gf4::ONE]);
    let mut received = codeword.map(Some);
    received[2] = Some(codeword[2] + Gf4::ONE);
    assert!(matches!(
        recover_gf4_erasure_42(received, Gf4EliminationBackend::TypedField),
        Err(Gf4Erasure42Error::InconsistentSurvivor { index: 2, .. })
    ));
}

fn make_received(codeword: [Gf4; 4], survivor_mask: u8) -> [Option<Gf4>; 4] {
    std::array::from_fn(|index| {
        if survivor_mask & (1 << index) == 0 {
            None
        } else {
            Some(codeword[index])
        }
    })
}

fn first_two_indices(survivor_mask: u8) -> [usize; 2] {
    let mut indices = (0..4).filter(|&index| survivor_mask & (1 << index) != 0);
    [indices.next().unwrap(), indices.next().unwrap()]
}
