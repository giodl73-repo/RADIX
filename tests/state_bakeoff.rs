use squarebit::{
    trace_graph_state_round, trace_workflow_claim, DimBit, ItemRelation, StateBakeoffError,
    StateLowering, StateMatrix,
};

fn state<const DIMENSIONS: usize>(value: u128) -> DimBit<DIMENSIONS> {
    DimBit::new(value).expect("test state fits")
}

fn matrix_from_packed<const ITEMS: usize, const DIMENSIONS: usize>(
    packed: u128,
) -> StateMatrix<ITEMS, DIMENSIONS> {
    let row_mask = (1_u128 << DIMENSIONS) - 1;
    StateMatrix::new(std::array::from_fn(|item| {
        state((packed >> (item * DIMENSIONS)) & row_mask)
    }))
    .unwrap()
}

fn relation_from_packed<const ITEMS: usize>(packed: u128) -> ItemRelation<ITEMS> {
    ItemRelation::new(std::array::from_fn(|source| {
        std::array::from_fn(|destination| packed & (1_u128 << (source * ITEMS + destination)) != 0)
    }))
    .unwrap()
}

fn graph_oracle<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 3>,
    relation: &ItemRelation<ITEMS>,
) -> (StateMatrix<ITEMS, 3>, usize) {
    let old = input.scalar_table();
    let mut next = old;
    let mut advanced = 0;
    for destination in 0..ITEMS {
        let reached =
            (0..ITEMS).any(|source| old[source][0] && relation.edges()[source][destination]);
        let candidate = reached && !old[destination][1] && !old[destination][2];
        next[destination][0] = candidate;
        next[destination][1] |= candidate;
        advanced += usize::from(candidate);
    }
    (StateMatrix::from_scalar_table(next).unwrap(), advanced)
}

fn workflow_oracle<const ITEMS: usize>(
    input: StateMatrix<ITEMS, 4>,
    selected: [bool; ITEMS],
) -> (StateMatrix<ITEMS, 4>, usize) {
    let mut next = input.scalar_table();
    let mut advanced = 0;
    for item in 0..ITEMS {
        let eligible =
            selected[item] && next[item][0] && !next[item][1] && !next[item][2] && !next[item][3];
        if eligible {
            next[item][1] = true;
            advanced += 1;
        }
    }
    (StateMatrix::from_scalar_table(next).unwrap(), advanced)
}

#[test]
fn graph_lowerings_match_oracle_for_every_two_item_state_and_relation() {
    for packed_state in 0_u128..(1 << 6) {
        let input = matrix_from_packed::<2, 3>(packed_state);
        if input
            .rows()
            .iter()
            .any(|row| row.value() & 1 != 0 && row.value() & 2 == 0)
        {
            continue;
        }
        for packed_relation in 0_u128..(1 << 4) {
            let relation = relation_from_packed(packed_relation);
            let expected = graph_oracle(input, &relation);
            for lowering in StateLowering::ALL {
                let trace = trace_graph_state_round(input, &relation, lowering).unwrap();
                assert_eq!((trace.state, trace.advanced_items), expected);
                assert!(trace.setup_conversion_excluded);
                assert!(trace.result_conversion_excluded);
                assert_eq!(trace.cost.relation_edges_examined, 4);
                assert_eq!(trace.cost.snapshot_bits, 6);
            }
        }
    }
}

#[test]
fn workflow_lowerings_match_oracle_for_every_two_item_state_and_selection() {
    for packed_state in 0_u128..(1 << 8) {
        let input = matrix_from_packed::<2, 4>(packed_state);
        for selection in 0_u128..4 {
            let selected = [selection & 1 != 0, selection & 2 != 0];
            let expected = workflow_oracle(input, selected);
            for lowering in StateLowering::ALL {
                let trace = trace_workflow_claim(input, selected, lowering).unwrap();
                assert_eq!((trace.state, trace.advanced_items), expected);
                assert_eq!(trace.cost.snapshot_bits, 8);
            }
        }
    }
}

#[test]
fn graph_invariant_failure_is_explicit_for_every_lowering() {
    let input = StateMatrix::<2, 3>::new([state(0b001), state(0)]).unwrap();
    let relation = relation_from_packed(0);
    for lowering in StateLowering::ALL {
        assert_eq!(
            trace_graph_state_round(input, &relation, lowering),
            Err(StateBakeoffError::FrontierNotVisited { item: 0 })
        );
    }
}

#[test]
fn bit_plane_item_bound_is_explicit() {
    let workflow = StateMatrix::<129, 4>::new(std::array::from_fn(|_| state(0))).unwrap();
    assert!(matches!(
        trace_workflow_claim(workflow, [false; 129], StateLowering::BitPlanes),
        Err(StateBakeoffError::BitPlaneItemLimit {
            items: 129,
            maximum: 128
        })
    ));
}

#[test]
fn storage_specific_cost_fields_do_not_leak_between_lowerings() {
    let input = StateMatrix::<3, 3>::new([state(0b011), state(0b010), state(0b110)]).unwrap();
    let relation = relation_from_packed(0b001_010_100);

    let packed = trace_graph_state_round(input, &relation, StateLowering::PackedRows).unwrap();
    assert!(packed.cost.row_reads > 0 && packed.cost.row_writes > 0);
    assert_eq!(packed.cost.plane_word_reads, 0);
    assert_eq!(packed.cost.scalar_cell_reads, 0);
    assert_eq!(packed.cost.sparse_membership_checks, 0);

    let planes = trace_graph_state_round(input, &relation, StateLowering::BitPlanes).unwrap();
    assert!(planes.cost.plane_word_reads > 0 && planes.cost.plane_word_writes > 0);
    assert_eq!(planes.cost.row_reads, 0);
    assert_eq!(planes.cost.scalar_cell_reads, 0);
    assert_eq!(planes.cost.sparse_membership_checks, 0);

    let scalar = trace_graph_state_round(input, &relation, StateLowering::ScalarCells).unwrap();
    assert!(scalar.cost.scalar_cell_reads > 0 && scalar.cost.scalar_cell_writes > 0);
    assert_eq!(scalar.cost.row_reads, 0);
    assert_eq!(scalar.cost.plane_word_reads, 0);
    assert_eq!(scalar.cost.sparse_membership_checks, 0);

    let sparse = trace_graph_state_round(input, &relation, StateLowering::SparsePlanes).unwrap();
    assert!(sparse.cost.sparse_membership_checks > 0);
    assert_eq!(sparse.cost.row_reads, 0);
    assert_eq!(sparse.cost.plane_word_reads, 0);
    assert_eq!(sparse.cost.scalar_cell_reads, 0);
}

#[test]
fn retained_fixtures_show_row_and_plane_access_tradeoff() {
    let workflow = StateMatrix::<8, 4>::new([
        state(1),
        state(1),
        state(1),
        state(1),
        state(1),
        state(1),
        state(1),
        state(1),
    ])
    .unwrap();
    let selected = [true, false, false, false, false, false, false, false];
    let row_claim = trace_workflow_claim(workflow, selected, StateLowering::PackedRows).unwrap();
    let plane_claim = trace_workflow_claim(workflow, selected, StateLowering::BitPlanes).unwrap();
    assert_eq!(row_claim.state, plane_claim.state);
    assert_eq!(row_claim.cost.row_reads, 1);
    assert_eq!(plane_claim.cost.plane_word_reads, 4);

    let graph = StateMatrix::<8, 3>::new([
        state(0b011),
        state(0b010),
        state(0b010),
        state(0b010),
        state(0b010),
        state(0b010),
        state(0b010),
        state(0b010),
    ])
    .unwrap();
    let relation = ItemRelation::new(std::array::from_fn(|source| {
        std::array::from_fn(|destination| destination == source + 1)
    }))
    .unwrap();
    let row_graph = trace_graph_state_round(graph, &relation, StateLowering::PackedRows).unwrap();
    let plane_graph = trace_graph_state_round(graph, &relation, StateLowering::BitPlanes).unwrap();
    assert_eq!(row_graph.state, plane_graph.state);
    assert_eq!(row_graph.cost.row_reads, 16);
    assert_eq!(row_graph.cost.row_writes, 8);
    assert_eq!(plane_graph.cost.plane_word_reads, 3);
    assert_eq!(plane_graph.cost.plane_word_writes, 2);
}
