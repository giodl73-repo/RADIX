//! EXP-004: private indexed row stores, not a StatsRepository replacement.
use super::*;
use std::num::NonZeroU32;
#[path = "sparse_access.rs"]
mod access;
#[path = "sparse_bridge.rs"]
mod bridge;
#[path = "sparse_lifecycle.rs"]
mod lifecycle;

#[cfg(miser_core_read)]
#[path = "sparse_core_trait.rs"]
mod core_trait;

#[cfg(all(miser_core_read, not(miser_query_read)))]
#[path = "sparse_core_read.rs"]
mod core_read;

#[cfg(miser_query_read)]
#[path = "sparse_query_read.rs"]
mod query_read;

pub(super) fn core_read_command(args: &[String]) -> Option<Result<(), String>> {
    #[cfg(miser_query_read)]
    {
        Some(query_read::run(args))
    }
    #[cfg(all(miser_core_read, not(miser_query_read)))]
    {
        Some(core_read::run(args))
    }
    #[cfg(not(miser_core_read))]
    {
        let _ = args;
        None
    }
}

pub(super) fn run_bridge(args: &[String]) -> Result<(), String> {
    bridge::run(args)
}

pub(super) fn run_lifecycle(args: &[String]) -> Result<(), String> {
    lifecycle::run(args)
}

pub(super) fn run_access(args: &[String]) -> Result<(), String> {
    access::run(args)
}

type Key = (PlayerId, Season, SeasonType);
fn key(row: &SeasonStats) -> Key {
    (row.player_id, row.season, row.season_type)
}

fn next_slot(len: usize) -> Result<NonZeroU32, String> {
    let value = len
        .checked_add(1)
        .and_then(|n| u32::try_from(n).ok())
        .and_then(NonZeroU32::new)
        .ok_or("sparse slot overflow")?;
    Ok(value)
}
fn put<T>(table: &mut Vec<T>, value: Option<T>) -> Result<Option<NonZeroU32>, String> {
    value
        .map(|v| {
            let slot = next_slot(table.len())?;
            table.push(v);
            Ok(slot)
        })
        .transpose()
}
fn get<T>(table: &[T], slot: Option<NonZeroU32>) -> Option<&T> {
    // Constructors are private; every stored slot was checked before insertion.
    slot.map(|s| &table[s.get() as usize - 1])
}

// One declaration drives packing, borrowing and materialization to prevent
// field-mapping drift. No payload width or internal Option is changed.
macro_rules! representation {
    ($($field:ident: $ty:ty),+ $(,)?) => {
        #[derive(Default)]
        struct Tables { $($field: Vec<$ty>,)+ }
        struct Slots { $($field: Option<NonZeroU32>,)+ }
        struct Hot {
            player_id: PlayerId, season: Season, season_type: SeasonType,
            position: Position, sweater_number: Option<u32>,
            team_stints: Vec<TeamStint>, totals: StatTotals, slots: Slots,
        }
        #[derive(Serialize)]
        struct View<'a> {
            player_id: PlayerId, season: Season, season_type: SeasonType,
            position: Position, sweater_number: Option<u32>,
            team_stints: &'a [TeamStint], totals: &'a StatTotals,
            $($field: Option<&'a $ty>,)+
        }
        impl Tables {
            fn pack(&mut self, row: SeasonStats) -> Result<Hot, String> {
                // Exhaustive destructuring makes new upstream fields a compile error.
                let SeasonStats { player_id, season, season_type, position,
                    sweater_number, team_stints, totals, $($field,)+ } = row;
                Ok(Hot { player_id, season, season_type, position, sweater_number,
                    team_stints, totals, slots: Slots { $($field: put(&mut self.$field, $field)?,)+ } })
            }
            fn view<'a>(&'a self, row: &'a Hot) -> View<'a> {
                View { player_id: row.player_id, season: row.season, season_type: row.season_type,
                    position: row.position, sweater_number: row.sweater_number,
                    team_stints: &row.team_stints, totals: &row.totals,
                    $($field: get(&self.$field, row.slots.$field),)+ }
            }
            fn occupancy(&self) -> Vec<usize> { vec![$(self.$field.len(),)+] }
            fn capacity_bytes(&self) -> usize { 0 $(+ self.$field.capacity() * size_of::<$ty>())+ }
        }
        impl<'a> View<'a> {
            fn inline(row: &'a SeasonStats) -> Self {
                Self { player_id: row.player_id, season: row.season, season_type: row.season_type,
                    position: row.position, sweater_number: row.sweater_number,
                    team_stints: &row.team_stints, totals: &row.totals,
                    $($field: row.$field.as_ref(),)+ }
            }
            fn materialize(&self) -> SeasonStats {
                SeasonStats { player_id: self.player_id, season: self.season, season_type: self.season_type,
                    position: self.position, sweater_number: self.sweater_number,
                    team_stints: self.team_stints.to_vec(), totals: self.totals.clone(),
                    $($field: self.$field.cloned(),)+ }
            }
        }
    }
}
representation! {
    realtime: RealtimeStats, advanced: AdvancedStats, goalie: GoalieSeasonStats,
    time_on_ice: TimeOnIceStats, goals_for_against: GoalsForAgainstStats,
    goalie_advanced: GoalieAdvancedStats, goalie_saves_by_strength: GoalieSavesByStrengthStats,
    goalie_bios: GoalieBios,
}

struct Inline {
    rows: Vec<SeasonStats>,
    index: HashMap<Key, usize>,
}
struct Sparse {
    rows: Vec<Hot>,
    index: HashMap<Key, usize>,
    tables: Tables,
}
trait Store {
    fn len(&self) -> usize;
    fn view(&self, index: usize) -> View<'_>;
    fn lookup(&self, key: &Key) -> Option<View<'_>>;
    fn index_capacity(&self) -> usize;
    fn row_capacity_bytes(&self) -> usize;
    fn payload_capacity_bytes(&self) -> usize {
        0
    }
}
impl Inline {
    fn build(rows: &[SeasonStats]) -> Result<Self, String> {
        let mut store = Self {
            rows: Vec::with_capacity(rows.len()),
            index: HashMap::with_capacity(rows.len()),
        };
        for row in rows {
            if store.index.insert(key(row), store.rows.len()).is_some() {
                return Err("duplicate row key".into());
            }
            store.rows.push(row.clone());
        }
        Ok(store)
    }
}
impl Sparse {
    fn build(rows: &[SeasonStats]) -> Result<Self, String> {
        let mut store = Self {
            rows: Vec::with_capacity(rows.len()),
            index: HashMap::with_capacity(rows.len()),
            tables: Tables::default(),
        };
        for row in rows {
            if store.index.insert(key(row), store.rows.len()).is_some() {
                return Err("duplicate row key".into());
            }
            store.rows.push(store.tables.pack(row.clone())?);
        }
        Ok(store)
    }
}
impl Store for Inline {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn view(&self, i: usize) -> View<'_> {
        View::inline(&self.rows[i])
    }
    fn lookup(&self, key: &Key) -> Option<View<'_>> {
        self.index.get(key).map(|&i| self.view(i))
    }
    fn index_capacity(&self) -> usize {
        self.index.capacity()
    }
    fn row_capacity_bytes(&self) -> usize {
        self.rows.capacity() * size_of::<SeasonStats>()
    }
}
impl Store for Sparse {
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn view(&self, i: usize) -> View<'_> {
        self.tables.view(&self.rows[i])
    }
    fn lookup(&self, key: &Key) -> Option<View<'_>> {
        self.index.get(key).map(|&i| self.view(i))
    }
    fn index_capacity(&self) -> usize {
        self.index.capacity()
    }
    fn row_capacity_bytes(&self) -> usize {
        self.rows.capacity() * size_of::<Hot>()
    }
    fn payload_capacity_bytes(&self) -> usize {
        self.tables.capacity_bytes()
    }
}
fn json_rows(store: &impl Store) -> Result<Vec<u8>, String> {
    let rows: Vec<_> = (0..store.len()).map(|i| store.view(i)).collect();
    serde_json::to_vec(&rows).map_err(|e| e.to_string())
}
fn check_rows(rows: &[SeasonStats]) -> Result<(), String> {
    let inline = Inline::build(rows)?;
    let sparse = Sparse::build(rows)?;
    for (i, expected) in rows.iter().enumerate() {
        if sparse.view(i).materialize() != *expected
            || sparse
                .lookup(&key(expected))
                .ok_or("missing indexed row")?
                .materialize()
                != *expected
        {
            return Err("full field/index parity failed".into());
        }
    }
    let expected = serde_json::to_vec(rows).map_err(|e| e.to_string())?;
    if json_rows(&inline)? != expected || json_rows(&sparse)? != expected {
        return Err("full row JSON parity failed".into());
    }
    Ok(())
}

// Real base rows plus explicitly synthetic enrichment. Stress intentionally
// places all payload kinds on all rows: a layout boundary, not legal hockey data.
fn enrich(rows: &mut [SeasonStats], mode: &str) -> Result<(), String> {
    if !["base", "rich-synthetic", "dense-stress-synthetic"].contains(&mode) {
        return Err("unknown occupancy".into());
    }
    for (i, row) in rows.iter_mut().enumerate() {
        if mode == "base" {
            continue;
        }
        let dense = mode == "dense-stress-synthetic";
        if dense || row.goalie.is_none() {
            row.realtime = Some(RealtimeStats {
                hits: i as u32,
                ..Default::default()
            });
            row.advanced = Some(AdvancedStats {
                xg: Some(0.0),
                cf_pct: Some(51.25),
                ..Default::default()
            });
            row.time_on_ice = Some(TimeOnIceStats {
                ot_time_on_ice_sec: Some(0),
                ..Default::default()
            });
            row.goals_for_against = Some(GoalsForAgainstStats {
                even_strength_goal_difference: -7,
                ..Default::default()
            });
        }
        if dense || row.goalie.is_some() {
            row.goalie.get_or_insert_with(GoalieSeasonStats::default);
            row.goalie_advanced = Some(GoalieAdvancedStats::default());
            row.goalie_saves_by_strength = Some(GoalieSavesByStrengthStats {
                sh_save_pct: Some(0.0),
                ..Default::default()
            });
            row.goalie_bios = Some(GoalieBios {
                birth_city: Some(format!("Synthetic city {i}")),
                draft_overall: Some("Undrafted".into()),
                ..Default::default()
            });
        }
    }
    Ok(())
}
fn normalized_rows(packages: &[SeasonPackage]) -> Result<Vec<SeasonStats>, String> {
    let mut rows = Vec::new();
    for package in packages {
        let repo = normalize(package)?;
        rows.extend(repo.iter_stats().cloned());
    }
    rows.sort_by_key(key);
    Ok(rows)
}
fn query(store: &impl Store, keys: &[Key]) -> u64 {
    let mut checksum = 0u64;
    for _ in 0..20 {
        // Exact-key lookups and sorted points traversal use the same view seam.
        let mut order: Vec<_> = keys
            .iter()
            .map(|k| store.lookup(k).expect("known key"))
            .collect();
        order.sort_by_key(|r| {
            (
                std::cmp::Reverse(r.totals.points),
                r.player_id,
                r.season,
                r.season_type,
            )
        });
        for row in order {
            checksum = checksum
                .wrapping_mul(31)
                .wrapping_add(u64::from(row.player_id.0));
            checksum = checksum.wrapping_add(u64::from(row.totals.points));
            checksum = checksum.wrapping_add(u64::from(row.realtime.map_or(0, |r| r.hits)));
            checksum = checksum.wrapping_add(u64::from(row.goalie.map_or(0, |r| r.wins)));
            checksum = checksum.wrapping_add(u64::from(row.goalie_bios.is_some()));
            for stint in row.team_stints {
                checksum = checksum.wrapping_add(u64::from(stint.gp));
            }
        }
    }
    black_box(checksum)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    variant: String,
    occupancy: String,
    rows: usize,
    index_capacity: usize,
    row_capacity_bytes: usize,
    payload_capacity_bytes: usize,
    construction: Allocation,
    query_20: Allocation,
    query_checksum: u64,
    serialization: Allocation,
    normalized_sha256: String,
    materialization: Allocation,
    materialized_sha256: String,
    conversion_coexistence: Option<Allocation>,
}
fn sample_store(
    store: impl Store,
    construction: Allocation,
    keys: &[Key],
    variant: &str,
    occupancy: &str,
) -> Result<Sample, String> {
    let (query_checksum, query_20) = measured(|| Ok(query(&store, keys)))?;
    let (bytes, serialization) = measured(|| json_rows(&store))?;
    let (materialized, materialization) = measured(|| {
        Ok((0..store.len())
            .map(|i| store.view(i).materialize())
            .collect::<Vec<_>>())
    })?;
    let materialized_sha256 = hash(&serde_json::to_vec(&materialized).map_err(|e| e.to_string())?);
    Ok(Sample {
        variant: variant.into(),
        occupancy: occupancy.into(),
        rows: store.len(),
        index_capacity: store.index_capacity(),
        row_capacity_bytes: store.row_capacity_bytes(),
        payload_capacity_bytes: store.payload_capacity_bytes(),
        construction,
        query_20,
        query_checksum,
        serialization,
        normalized_sha256: hash(&bytes),
        materialization,
        materialized_sha256,
        conversion_coexistence: None,
    })
}
fn child(root: &Path, variant: &str, occupancy: &str) -> Result<Sample, String> {
    let packages = stints::corpus(root)?;
    let mut rows = normalized_rows(&packages[..8])?;
    enrich(&mut rows, occupancy)?;
    let keys: Vec<_> = rows.iter().map(key).collect();
    match variant {
        "inline" => {
            let (store, allocation) = measured(|| Inline::build(&rows))?;
            sample_store(store, allocation, &keys, variant, occupancy)
        }
        "sparse" => {
            let (store, allocation) = measured(|| Sparse::build(&rows))?;
            let mut sample = sample_store(store, allocation, &keys, variant, occupancy)?;
            // Start before both new owners; baseline remains alive until finish.
            // This captures duplicate strings/stints, both row stores and indices.
            let (both, coexistence) = measured(|| {
                let baseline = Inline::build(&rows)?;
                let candidate = Sparse::build(&baseline.rows)?;
                Ok((baseline, candidate))
            })?;
            black_box(&both);
            sample.conversion_coexistence = Some(coexistence);
            Ok(sample)
        }
        _ => Err("unknown representation".into()),
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema_version: u32,
    experiment: String,
    scope: String,
    source_revision: String,
    catalog_sha256: String,
    adapter_lock_sha256: String,
    miser_revision: String,
    miser_dirty: bool,
    platform: String,
    rustc: String,
    profile: String,
    pointer_bits: u32,
    allocator: String,
    parity_packages: usize,
    parity_rows: usize,
    repetitions: usize,
    inline_row_bytes: usize,
    hot_row_bytes: usize,
    table_owner_bytes: usize,
    base_occupancy: Vec<usize>,
    samples: Vec<Sample>,
}
fn validate(report: &Report) -> Result<(), String> {
    let hex = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit());
    if report.schema_version != 1
        || report.experiment != "MISER-EXP-004"
        || report.scope != "native-private-indexed-row-store-first-eight"
        || report.source_revision != SOURCE
        || report.catalog_sha256 != CATALOG_SHA256
        || !hex(&report.adapter_lock_sha256, 64)
        || !hex(&report.miser_revision, 40)
        || report.parity_packages != 75
        || report.parity_rows != 48674
        || !(2..=10).contains(&report.repetitions)
        || report.samples.len() != report.repetitions * 6
        || ![32, 64].contains(&report.pointer_bits)
        || report.platform.is_empty()
        || !report.rustc.starts_with("rustc ")
        || !["debug", "release"].contains(&report.profile.as_str())
        || report.allocator != "std::alloc::System with requested-byte counters"
        || report.base_occupancy.len() != 8
        || report.base_occupancy.iter().any(|&n| n > 6304)
        || report.inline_row_bytes == 0
        || report.hot_row_bytes == 0
        || report.table_owner_bytes == 0
    {
        return Err("invalid sparse report provenance/workload".into());
    }
    for (case, samples) in report
        .samples
        .chunks_exact(report.repetitions * 2)
        .enumerate()
    {
        let occupancy = ["base", "rich-synthetic", "dense-stress-synthetic"][case];
        let first = &samples[0];
        for (round, pair) in samples.chunks_exact(2).enumerate() {
            let order = if round % 2 == 0 {
                ["inline", "sparse"]
            } else {
                ["sparse", "inline"]
            };
            for (s, variant) in pair.iter().zip(order) {
                if s.variant != variant
                    || s.occupancy != occupancy
                    || s.rows != 6304
                    || s.index_capacity != first.index_capacity
                    || s.index_capacity < s.rows
                    || !hex(&s.normalized_sha256, 64)
                    || s.normalized_sha256 != first.normalized_sha256
                    || s.materialized_sha256 != s.normalized_sha256
                    || s.query_checksum != first.query_checksum
                    || s.conversion_coexistence.is_some() != (variant == "sparse")
                    || s.row_capacity_bytes
                        != s.rows
                            * if variant == "sparse" {
                                report.hot_row_bytes
                            } else {
                                report.inline_row_bytes
                            }
                    || (variant == "inline" && s.payload_capacity_bytes != 0)
                {
                    return Err(
                        "sparse sample order, lookup capacity, or semantics mismatch".into(),
                    );
                }
                for a in [
                    &s.construction,
                    &s.query_20,
                    &s.serialization,
                    &s.materialization,
                ]
                .into_iter()
                .chain(s.conversion_coexistence.iter())
                {
                    if a.retained_requested_bytes > a.peak_requested_bytes
                        || a.peak_requested_bytes > a.cumulative_requested_bytes
                    {
                        return Err("invalid allocation bounds".into());
                    }
                }
                if let Some(c) = &s.conversion_coexistence
                    && c.retained_requested_bytes < s.construction.retained_requested_bytes
                {
                    return Err("conversion omits candidate owner".into());
                }
            }
            let inline = pair.iter().find(|s| s.variant == "inline").unwrap();
            let sparse = pair.iter().find(|s| s.variant == "sparse").unwrap();
            let coexistence = sparse.conversion_coexistence.as_ref().unwrap();
            let combined = inline
                .construction
                .retained_requested_bytes
                .checked_add(sparse.construction.retained_requested_bytes)
                .ok_or("combined allocation overflow")?;
            if coexistence.retained_requested_bytes != combined {
                return Err("conversion must retain both complete indexed stores".into());
            }
        }
    }
    Ok(())
}
pub(super) fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 2 && args[0] == "validate-sparse" {
        let report = serde_json::from_slice(&fs::read(&args[1]).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        validate(&report)?;
        println!("Sparse report provenance, order, bounds and semantics valid.");
        return Ok(());
    }
    if args.len() == 4 && args[0] == "__sparse" {
        println!(
            "{}",
            serde_json::to_string(&child(Path::new(&args[1]), &args[2], &args[3])?)
                .map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    if args.len() != 4 || args[0] != "sparse" {
        return Err("usage: sparse CORPUS REPS NEW_REPORT | validate-sparse REPORT".into());
    }
    let repetitions: usize = args[2].parse().map_err(|_| "invalid repetitions")?;
    if !(2..=10).contains(&repetitions) {
        return Err("repetitions must be 2..=10".into());
    }
    if Path::new(&args[3]).exists() {
        return Err("output already exists".into());
    }
    let packages = stints::corpus(Path::new(&args[1]))?;
    let mut parity_rows = 0;
    for package in &packages {
        let rows = normalized_rows(std::slice::from_ref(package))?;
        check_rows(&rows)?;
        parity_rows += rows.len();
    }
    let base_rows = normalized_rows(&packages[..8])?;
    for mode in ["rich-synthetic", "dense-stress-synthetic"] {
        let mut rows = base_rows.clone();
        enrich(&mut rows, mode)?;
        check_rows(&rows)?;
    }
    let base_occupancy = Sparse::build(&base_rows)?.tables.occupancy();
    let mut samples = Vec::new();
    for occupancy in ["base", "rich-synthetic", "dense-stress-synthetic"] {
        for round in 0..repetitions {
            let order = if round % 2 == 0 {
                ["inline", "sparse"]
            } else {
                ["sparse", "inline"]
            };
            for variant in order {
                let output = Command::new(env::current_exe().map_err(|e| e.to_string())?)
                    .args(["__sparse", &args[1], variant, occupancy])
                    .output()
                    .map_err(|e| e.to_string())?;
                if !output.status.success() {
                    return Err(String::from_utf8_lossy(&output.stderr).into());
                }
                samples.push(serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?);
            }
        }
    }
    let report = Report {
        schema_version: 1,
        experiment: "MISER-EXP-004".into(),
        scope: "native-private-indexed-row-store-first-eight".into(),
        source_revision: SOURCE.into(),
        catalog_sha256: CATALOG_SHA256.into(),
        adapter_lock_sha256: hash(include_bytes!("../Cargo.lock")),
        miser_revision: text_command(&["git", "rev-parse", "HEAD"])?,
        miser_dirty: !text_command(&["git", "status", "--porcelain"])?.is_empty(),
        platform: format!("{}-{}", env::consts::OS, env::consts::ARCH),
        rustc: text_command(&["rustc", "--version", "--verbose"])?,
        profile: if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
        .into(),
        pointer_bits: usize::BITS,
        allocator: "std::alloc::System with requested-byte counters".into(),
        parity_packages: 75,
        parity_rows,
        repetitions,
        inline_row_bytes: size_of::<SeasonStats>(),
        hot_row_bytes: size_of::<Hot>(),
        table_owner_bytes: size_of::<Tables>(),
        base_occupancy,
        samples,
    };
    validate(&report)?;
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[3])
        .map_err(|e| e.to_string())?;
    file.write_all(
        (serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n").as_bytes(),
    )
    .map_err(|e| e.to_string())?;
    println!(
        "Full field/JSON parity on {parity_rows} real rows plus synthetic enrichment; saved {}",
        args[3]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row() -> SeasonStats {
        SeasonStatsBuilder::new(
            PlayerId(1),
            Season(20252026),
            SeasonType::Regular,
            Position::Center,
        )
        .with_totals(StatTotals::default())
        .add_team_stint(TeamStint {
            team: TeamAbbr("HISTORIC".into()),
            started: Some("1900-01-01".into()),
            ended: None,
            gp: 0,
            goals: 0,
            assists: 0,
            points: 0,
            goalie: None,
        })
        .try_build()
        .unwrap()
    }
    #[test]
    fn empty_and_full_missingness_zero_nonzero_strings_and_index_parity() {
        check_rows(&[]).unwrap();
        let base = row();
        check_rows(std::slice::from_ref(&base)).unwrap();
        let mut rows = vec![base];
        enrich(&mut rows, "dense-stress-synthetic").unwrap();
        rows[0].sweater_number = Some(u32::MAX);
        rows[0].realtime.as_mut().unwrap().hits = u32::MAX;
        rows[0].advanced.as_mut().unwrap().xg = Some(1234.56789);
        rows[0].goalie.as_mut().unwrap().ties = Some(0);
        check_rows(&rows).unwrap();
        let store = Sparse::build(&rows).unwrap();
        assert!(
            store
                .lookup(&(PlayerId(2), Season(20252026), SeasonType::Regular))
                .is_none()
        );
        let mut different = rows[0].clone();
        different.season_type = SeasonType::Playoff;
        rows.push(different);
        check_rows(&rows).unwrap();
        rows.push(rows[0].clone());
        assert!(Sparse::build(&rows).is_err());
        assert!(Inline::build(&rows).is_err());
    }
    #[test]
    fn slot_boundary_is_checked_before_mutation() {
        assert_eq!(next_slot(0).unwrap().get(), 1);
        assert_eq!(next_slot(u32::MAX as usize - 1).unwrap().get(), u32::MAX);
        assert!(next_slot(u32::MAX as usize).is_err());
        assert!(next_slot(usize::MAX).is_err());
        let mut table = Vec::<u64>::new();
        assert_eq!(put(&mut table, None).unwrap(), None);
        let slot = put(&mut table, Some(0)).unwrap();
        assert_eq!(get(&table, slot), Some(&0));
    }
    fn fixture() -> Report {
        let allocation = || Allocation {
            retained_requested_bytes: 10,
            peak_requested_bytes: 20,
            allocation_calls: 1,
            cumulative_requested_bytes: 30,
            elapsed_ns: 1,
        };
        let mut samples = Vec::new();
        for occupancy in ["base", "rich-synthetic", "dense-stress-synthetic"] {
            for variant in ["inline", "sparse", "sparse", "inline"] {
                samples.push(Sample {
                    variant: variant.into(),
                    occupancy: occupancy.into(),
                    rows: 6304,
                    index_capacity: 7168,
                    row_capacity_bytes: 6304 * if variant == "inline" { 816 } else { 192 },
                    payload_capacity_bytes: 0,
                    construction: allocation(),
                    query_20: allocation(),
                    query_checksum: 7,
                    serialization: allocation(),
                    normalized_sha256: "a".repeat(64),
                    materialization: allocation(),
                    materialized_sha256: "a".repeat(64),
                    conversion_coexistence: (variant == "sparse").then(|| Allocation {
                        retained_requested_bytes: 20,
                        ..allocation()
                    }),
                });
            }
        }
        // Fabricated structural fixture; never benchmark evidence.
        Report {
            schema_version: 1,
            experiment: "MISER-EXP-004".into(),
            scope: "native-private-indexed-row-store-first-eight".into(),
            source_revision: SOURCE.into(),
            catalog_sha256: CATALOG_SHA256.into(),
            adapter_lock_sha256: "b".repeat(64),
            miser_revision: "c".repeat(40),
            miser_dirty: false,
            platform: "fixture".into(),
            rustc: "rustc fixture".into(),
            profile: "release".into(),
            pointer_bits: 64,
            allocator: "std::alloc::System with requested-byte counters".into(),
            parity_packages: 75,
            parity_rows: 48674,
            repetitions: 2,
            inline_row_bytes: 816,
            hot_row_bytes: 192,
            table_owner_bytes: 192,
            base_occupancy: vec![0; 8],
            samples,
        }
    }
    #[test]
    fn report_rejects_drift_bad_order_missing_owners_and_impossible_bounds() {
        assert!(validate(&fixture()).is_ok());
        let mut r = fixture();
        r.samples.swap(0, 1);
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].query_checksum = 8;
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].normalized_sha256 = "d".repeat(64);
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].materialized_sha256 = "d".repeat(64);
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].rows -= 1;
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].index_capacity = 0;
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].conversion_coexistence = None;
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].construction.peak_requested_bytes = 9;
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.base_occupancy.push(0);
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.catalog_sha256 = "f".repeat(64);
        assert!(validate(&r).is_err());
        let mut r = fixture();
        r.samples[1].construction.retained_requested_bytes = 15;
        r.samples[1].construction.peak_requested_bytes = 25;
        r.samples[1]
            .conversion_coexistence
            .as_mut()
            .unwrap()
            .retained_requested_bytes = 25;
        r.samples[1]
            .conversion_coexistence
            .as_mut()
            .unwrap()
            .peak_requested_bytes = 25;
        assert!(validate(&r).is_ok()); // No forced memory improvement.
    }
}
