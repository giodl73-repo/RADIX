//! EXP-005: lazy borrowed access; no consumer storage or public API changes.
use super::*;
use icelines_sources::schema::{SkaterRealtime, SkaterTimeOnIce};
use std::io::Write;

pub(super) const RT_SHA: &str = "048d8b6c9c7e30f01f0e1f137210c49321b78c27789f705656a884396dc12b65";
pub(super) const TOI_SHA: &str = "117487479617cd07c8c3f0bbfa5ec4af3d1be6c85861abf79f9626cd13e5c689";

// Private proof of the proposed compatibility seam. The payload references are
// resolved only when requested. It cannot masquerade as &SeasonStats.
#[derive(Clone, Copy)]
pub(super) enum RowRef<'a> {
    Inline(&'a SeasonStats),
    Sparse(&'a Hot, &'a Tables),
    Mutable(&'a Hot, &'a lifecycle::OwnedTables),
}
macro_rules! payload_access {
    ($($field:ident: $ty:ty),+ $(,)?) => {
        impl<'a> RowRef<'a> {
            $(pub(super) fn $field(self) -> Option<&'a $ty> {
                match self { Self::Inline(row) => row.$field.as_ref(),
                    Self::Sparse(row,tables) => get(&tables.$field,row.slots.$field),
                    Self::Mutable(row,tables) => tables.$field(row) }
            })+
        }
    }
}
payload_access! {
    realtime: RealtimeStats, advanced: AdvancedStats, goalie: GoalieSeasonStats,
    time_on_ice: TimeOnIceStats, goals_for_against: GoalsForAgainstStats,
    goalie_advanced: GoalieAdvancedStats, goalie_saves_by_strength: GoalieSavesByStrengthStats,
    goalie_bios: GoalieBios,
}
impl<'a> RowRef<'a> {
    pub(super) fn position(self) -> Position {
        match self {
            Self::Inline(row) => row.position,
            Self::Sparse(row, _) | Self::Mutable(row, _) => row.position,
        }
    }
    pub(super) fn sweater_number(self) -> Option<u32> {
        match self {
            Self::Inline(row) => row.sweater_number,
            Self::Sparse(row, _) | Self::Mutable(row, _) => row.sweater_number,
        }
    }
    pub(super) fn full(self) -> View<'a> {
        // Resolve every field only at a full-row serialization/materialization boundary.
        let mut view = match self {
            Self::Inline(row) => View::inline(row),
            Self::Sparse(row, tables) => tables.view(row),
            Self::Mutable(row, tables) => tables.view(row),
        };
        view.position = self.position();
        view.sweater_number = self.sweater_number();
        view.realtime = self.realtime();
        view.advanced = self.advanced();
        view.goalie = self.goalie();
        view.time_on_ice = self.time_on_ice();
        view.goals_for_against = self.goals_for_against();
        view.goalie_advanced = self.goalie_advanced();
        view.goalie_saves_by_strength = self.goalie_saves_by_strength();
        view.goalie_bios = self.goalie_bios();
        view
    }
}
// Shape of a possible new player view; not a replacement public definition.
#[allow(dead_code)]
struct PlayerRef<'a> {
    identity: &'a PlayerIdentity,
    stats: RowRef<'a>,
    contract: Option<&'a icelines_core::contract::PlayerContract>,
}
pub(super) trait Read {
    fn key(&self) -> Key;
    fn totals(&self) -> &StatTotals;
    fn stints(&self) -> &[TeamStint];
    fn realtime(&self) -> Option<&RealtimeStats>;
    fn toi(&self) -> Option<&TimeOnIceStats>;
}
impl Read for &SeasonStats {
    fn key(&self) -> Key {
        key(self)
    }
    fn totals(&self) -> &StatTotals {
        &self.totals
    }
    fn stints(&self) -> &[TeamStint] {
        &self.team_stints
    }
    fn realtime(&self) -> Option<&RealtimeStats> {
        self.realtime.as_ref()
    }
    fn toi(&self) -> Option<&TimeOnIceStats> {
        self.time_on_ice.as_ref()
    }
}
impl Read for View<'_> {
    fn key(&self) -> Key {
        (self.player_id, self.season, self.season_type)
    }
    fn totals(&self) -> &StatTotals {
        self.totals
    }
    fn stints(&self) -> &[TeamStint] {
        self.team_stints
    }
    fn realtime(&self) -> Option<&RealtimeStats> {
        self.realtime
    }
    fn toi(&self) -> Option<&TimeOnIceStats> {
        self.time_on_ice
    }
}
impl Read for RowRef<'_> {
    fn key(&self) -> Key {
        match self {
            Self::Inline(row) => key(row),
            Self::Sparse(row, _) | Self::Mutable(row, _) => {
                (row.player_id, row.season, row.season_type)
            }
        }
    }
    fn totals(&self) -> &StatTotals {
        match self {
            Self::Inline(row) => &row.totals,
            Self::Sparse(row, _) | Self::Mutable(row, _) => &row.totals,
        }
    }
    fn stints(&self) -> &[TeamStint] {
        match self {
            Self::Inline(row) => &row.team_stints,
            Self::Sparse(row, _) | Self::Mutable(row, _) => &row.team_stints,
        }
    }
    fn realtime(&self) -> Option<&RealtimeStats> {
        (*self).realtime()
    }
    fn toi(&self) -> Option<&TimeOnIceStats> {
        (*self).time_on_ice()
    }
}
#[derive(Serialize)]
struct Projection<'a> {
    key: Key,
    gp: u32,
    points: u32,
    team: Option<&'a str>,
    hits: Option<u32>,
    blocked_shots: Option<u32>,
    toi_sec: Option<u32>,
    overtime_sec: Option<u32>,
    shifts_per_game: Option<f32>,
}
fn project(row: &impl Read, reports: bool) -> Projection<'_> {
    let rt = if reports { row.realtime() } else { None };
    let toi = if reports { row.toi() } else { None };
    Projection {
        key: row.key(),
        gp: row.totals().gp,
        points: row.totals().points,
        team: row.stints().last().map(|s| s.team.0.as_str()),
        hits: rt.map(|r| r.hits),
        blocked_shots: rt.map(|r| r.blocked_shots),
        toi_sec: toi.map(|r| r.time_on_ice_per_game_sec),
        overtime_sec: toi.and_then(|r| r.ot_time_on_ice_sec),
        shifts_per_game: toi.map(|r| r.shifts_per_game),
    }
}
impl Projection<'_> {
    fn digest(&self, mut n: u64) -> u64 {
        let mut add = |v: u64| {
            n = n.wrapping_mul(31).wrapping_add(v);
        };
        for v in [self.key.0.0, self.key.1.0, self.gp, self.points] {
            add(u64::from(v));
        }
        add(u64::from(self.key.2 == SeasonType::Playoff));
        add(u64::from(self.team.is_some()));
        for b in self.team.unwrap_or("").bytes() {
            add(u64::from(b));
        }
        for value in [
            self.hits,
            self.blocked_shots,
            self.toi_sec,
            self.overtime_sec,
            self.shifts_per_game.map(f32::to_bits),
        ] {
            add(u64::from(value.is_some()));
            add(u64::from(value.unwrap_or(0)));
        }
        n
    }
}
fn ordered<R: Read>(keys: &[Key], lookup: impl Fn(&Key) -> R) -> Vec<R> {
    let mut rows: Vec<_> = keys
        .iter()
        .map(lookup)
        .filter(|r| r.totals().gp >= 10)
        .collect();
    rows.sort_by_key(|r| (std::cmp::Reverse(r.totals().points), r.key()));
    rows
}
pub(super) fn query<R: Read>(
    keys: &[Key],
    lookup: impl Fn(&Key) -> R,
    reports: bool,
) -> (u64, usize) {
    let mut checksum = 0;
    let mut count = 0;
    for _ in 0..20 {
        let rows = ordered(keys, &lookup);
        count = rows.len();
        for row in &rows {
            checksum = project(row, reports).digest(checksum);
        }
    }
    (black_box(checksum), count)
}
pub(super) fn projections<R: Read>(
    keys: &[Key],
    lookup: impl Fn(&Key) -> R,
    reports: bool,
) -> Result<Vec<u8>, String> {
    let rows = ordered(keys, lookup);
    serde_json::to_vec(&rows.iter().map(|r| project(r, reports)).collect::<Vec<_>>())
        .map_err(|e| e.to_string())
}
fn lazy<'a>(store: &'a Sparse, key: &Key) -> RowRef<'a> {
    RowRef::Sparse(&store.rows[store.index[key]], &store.tables)
}

#[derive(Deserialize)]
struct ToiFile {
    data: Vec<SkaterTimeOnIce>,
    total: usize,
}
type ReportMaps = (HashMap<u32, SkaterRealtime>, HashMap<u32, SkaterTimeOnIce>);
fn report_maps(rt: &Path, toi: &Path) -> Result<ReportMaps, String> {
    let rt = fs::read(rt).map_err(|e| e.to_string())?;
    let toi = fs::read(toi).map_err(|e| e.to_string())?;
    if hash(&rt) != RT_SHA || hash(&toi) != TOI_SHA {
        return Err("actual report bytes differ from pinned inputs".into());
    }
    let rt: Vec<SkaterRealtime> = serde_json::from_slice(&rt).map_err(|e| e.to_string())?;
    let toi: ToiFile = serde_json::from_slice(&toi).map_err(|e| e.to_string())?;
    if rt.len() != 940
        || toi.data.len() != 940
        || toi.total != 940
        || toi.data.iter().any(|r| r.season_id != Some(20252026))
    {
        return Err("report count/season mismatch".into());
    }
    // Last input row wins, matching the pinned loader's collected maps.
    Ok((
        rt.into_iter().map(|r| (r.player_id, r)).collect(),
        toi.data.into_iter().map(|r| (r.player_id, r)).collect(),
    ))
}
pub(super) fn rows(
    root: &Path,
    rt: &Path,
    toi: &Path,
    case: &str,
) -> Result<Vec<SeasonStats>, String> {
    let packages = stints::corpus(root)?;
    let (rt, toi) = report_maps(rt, toi)?;
    if !["base", "cached-reports"].contains(&case) {
        return Err("unknown case".into());
    }
    let mut rows = Vec::new();
    let mut enriched = 0;
    for package in &packages[..8] {
        let mut repo = normalize(package)?;
        if case == "cached-reports"
            && package.season == 20252026
            && package.season_type == SeasonType::Regular
        {
            let stats: HashMap<_, _> = package.stats.iter().map(|r| (r.player_id, r)).collect();
            let mut seen = HashSet::new();
            for bio in package
                .bios
                .iter()
                .rev()
                .filter(|b| seen.insert(b.player_id))
            {
                let Some(position) = Position::from_api_code(&bio.position_code) else {
                    continue;
                };
                if position == Position::Goalie {
                    continue;
                }
                let row = build_skater_stats(
                    PlayerId(bio.player_id),
                    Season(package.season),
                    package.season_type,
                    position,
                    bio,
                    stats.get(&bio.player_id).copied(),
                    rt.get(&bio.player_id),
                    toi.get(&bio.player_id),
                    None,
                )
                .map_err(|e| e.to_string())?;
                if row.realtime.is_some() && row.time_on_ice.is_some() {
                    enriched += 1;
                }
                repo.upsert_stats(row).map_err(|e| e.to_string())?;
            }
        }
        rows.extend(repo.iter_stats().cloned());
    }
    if case == "cached-reports" && enriched != 873 {
        return Err(format!("expected 873 matched rich skaters, got {enriched}"));
    }
    rows.sort_by_key(key);
    Ok(rows)
}
fn parity(rows: &[SeasonStats]) -> Result<(), String> {
    check_rows(rows)?;
    let inline = Inline::build(rows)?;
    let sparse = Sparse::build(rows)?;
    let keys: Vec<_> = rows.iter().map(key).collect();
    for row in rows {
        if lazy(&sparse, &key(row)).full().materialize() != *row
            || RowRef::Inline(row).full().materialize() != *row
        {
            return Err("lazy full-field parity failed".into());
        }
        if serde_json::to_vec(&lazy(&sparse, &key(row)).full()).map_err(|e| e.to_string())?
            != serde_json::to_vec(row).map_err(|e| e.to_string())?
        {
            return Err("lazy full JSON parity failed".into());
        }
    }
    for reports in [false, true] {
        let direct = projections(&keys, |k| &inline.rows[inline.index[k]], reports)?;
        let eager = projections(&keys, |k| sparse.lookup(k).unwrap(), reports)?;
        let compact = projections(&keys, |k| lazy(&sparse, k), reports)?;
        if direct != eager || direct != compact {
            return Err("complete sorted query projection mismatch".into());
        }
    }
    Ok(())
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct QuerySample {
    pub(super) profile: String,
    pub(super) allocation: Allocation,
    pub(super) checksum: u64,
    pub(super) result_rows: usize,
    pub(super) projection_sha256: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    variant: String,
    case: String,
    rows: usize,
    realtime_present: usize,
    toi_present: usize,
    construction: Allocation,
    normalized_sha256: String,
    queries: Vec<QuerySample>,
}
pub(super) fn measure_queries<R: Read>(
    keys: &[Key],
    lookup: impl Fn(&Key) -> R,
) -> Result<Vec<QuerySample>, String> {
    [false, true]
        .into_iter()
        .map(|reports| {
            let ((checksum, result_rows), allocation) =
                measured(|| Ok(query(keys, &lookup, reports)))?;
            let bytes = projections(keys, &lookup, reports)?;
            Ok(QuerySample {
                profile: if reports {
                    "report-projection"
                } else {
                    "hot-projection"
                }
                .into(),
                allocation,
                checksum,
                result_rows,
                projection_sha256: hash(&bytes),
            })
        })
        .collect()
}
fn sample(args: &[String]) -> Result<Sample, String> {
    let input = rows(
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
        &args[5],
    )?;
    let keys: Vec<_> = input.iter().map(key).collect();
    let realtime_present = input.iter().filter(|r| r.realtime.is_some()).count();
    let toi_present = input.iter().filter(|r| r.time_on_ice.is_some()).count();
    let variant = &args[4];
    let (construction, queries, bytes) = match variant.as_str() {
        "inline-direct" => {
            let (store, a) = measured(|| Inline::build(&input))?;
            let q = measure_queries(&keys, |k| &store.rows[store.index[k]])?;
            (a, q, json_rows(&store)?)
        }
        "sparse-eager" | "sparse-lazy" => {
            let (store, a) = measured(|| Sparse::build(&input))?;
            let q = if variant == "sparse-eager" {
                measure_queries(&keys, |k| store.lookup(k).unwrap())?
            } else {
                measure_queries(&keys, |k| lazy(&store, k))?
            };
            (a, q, json_rows(&store)?)
        }
        _ => return Err("unknown access variant".into()),
    };
    Ok(Sample {
        variant: variant.clone(),
        case: args[5].clone(),
        rows: input.len(),
        realtime_present,
        toi_present,
        construction,
        normalized_sha256: hash(&bytes),
        queries,
    })
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema_version: u32,
    experiment: String,
    scope: String,
    source_revision: String,
    catalog_sha256: String,
    rt_sha256: String,
    toi_sha256: String,
    realtime_season_context: String,
    adapter_lock_sha256: String,
    miser_revision: String,
    miser_dirty: bool,
    platform: String,
    rustc: String,
    profile: String,
    pointer_bits: u32,
    allocator: String,
    repetitions: usize,
    direct_handle_bytes: usize,
    eager_handle_bytes: usize,
    lazy_handle_bytes: usize,
    current_player_view_bytes: usize,
    proposed_player_view_bytes: usize,
    samples: Vec<Sample>,
}
fn validate(r: &Report) -> Result<(), String> {
    let hex = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit());
    if r.schema_version != 1
        || r.experiment != "MISER-EXP-005"
        || r.scope != "native-borrowed-access-first-eight"
        || r.source_revision != SOURCE
        || r.catalog_sha256 != CATALOG_SHA256
        || r.rt_sha256 != RT_SHA
        || r.toi_sha256 != TOI_SHA
        || r.realtime_season_context
            != "20252026 regular supplied by cache path; rows contain no seasonId"
        || !hex(&r.adapter_lock_sha256, 64)
        || !hex(&r.miser_revision, 40)
        || !(2..=10).contains(&r.repetitions)
        || r.samples.len() != r.repetitions * 6
        || ![32, 64].contains(&r.pointer_bits)
        || r.platform.is_empty()
        || !r.rustc.starts_with("rustc ")
        || !["debug", "release"].contains(&r.profile.as_str())
        || r.allocator != "std::alloc::System with requested-byte counters"
        || [
            r.direct_handle_bytes,
            r.eager_handle_bytes,
            r.lazy_handle_bytes,
            r.current_player_view_bytes,
            r.proposed_player_view_bytes,
        ]
        .contains(&0)
    {
        return Err("invalid access provenance/workload".into());
    }
    for (case, samples) in r.samples.chunks_exact(r.repetitions * 3).enumerate() {
        let expected_case = ["base", "cached-reports"][case];
        let first = &samples[0];
        for (round, triplet) in samples.chunks_exact(3).enumerate() {
            let order = if round % 2 == 0 {
                ["inline-direct", "sparse-eager", "sparse-lazy"]
            } else {
                ["sparse-lazy", "sparse-eager", "inline-direct"]
            };
            for (s, variant) in triplet.iter().zip(order) {
                let (rt_present, toi_present) = if case == 0 { (0, 0) } else { (910, 895) };
                if s.variant != variant
                    || s.case != expected_case
                    || s.rows != 6304
                    || s.realtime_present != rt_present
                    || s.toi_present != toi_present
                    || !hex(&s.normalized_sha256, 64)
                    || s.normalized_sha256 != first.normalized_sha256
                    || s.queries.len() != 2
                {
                    return Err("invalid access sample order/counts/parity".into());
                }
                let a = &s.construction;
                if a.retained_requested_bytes > a.peak_requested_bytes
                    || a.peak_requested_bytes > a.cumulative_requested_bytes
                {
                    return Err("invalid construction bounds".into());
                }
                for (i, q) in s.queries.iter().enumerate() {
                    let base = &first.queries[i];
                    let a = &q.allocation;
                    if q.profile != ["hot-projection", "report-projection"][i]
                        || q.result_rows == 0
                        || q.result_rows > s.rows
                        || q.result_rows != base.result_rows
                        || q.checksum != base.checksum
                        || !hex(&q.projection_sha256, 64)
                        || q.projection_sha256 != base.projection_sha256
                        || a.retained_requested_bytes != 0
                        || a.peak_requested_bytes > a.cumulative_requested_bytes
                    {
                        return Err("invalid query bounds or semantics".into());
                    }
                }
            }
        }
    }
    Ok(())
}
pub(super) fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 2 && args[0] == "validate-access" {
        let r = serde_json::from_slice(&fs::read(&args[1]).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        validate(&r)?;
        println!("Access report provenance, order, occupancy and query parity valid.");
        return Ok(());
    }
    if args.len() == 6 && args[0] == "__access" {
        println!(
            "{}",
            serde_json::to_string(&sample(args)?).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    if args.len() != 6 || args[0] != "access" {
        return Err(
            "usage: access CORPUS REALTIME_FILE TOI_FILE REPS NEW_REPORT | validate-access REPORT"
                .into(),
        );
    }
    let repetitions: usize = args[4].parse().map_err(|_| "invalid repetitions")?;
    if !(2..=10).contains(&repetitions) || Path::new(&args[5]).exists() {
        return Err("repetitions must be 2..=10; output must be new".into());
    }
    for case in ["base", "cached-reports"] {
        parity(&rows(
            Path::new(&args[1]),
            Path::new(&args[2]),
            Path::new(&args[3]),
            case,
        )?)?;
    }
    let mut samples = Vec::new();
    for case in ["base", "cached-reports"] {
        for round in 0..repetitions {
            let order = if round % 2 == 0 {
                ["inline-direct", "sparse-eager", "sparse-lazy"]
            } else {
                ["sparse-lazy", "sparse-eager", "inline-direct"]
            };
            for variant in order {
                let output = Command::new(env::current_exe().map_err(|e| e.to_string())?)
                    .args(["__access", &args[1], &args[2], &args[3], variant, case])
                    .output()
                    .map_err(|e| e.to_string())?;
                if !output.status.success() {
                    return Err(String::from_utf8_lossy(&output.stderr).into());
                }
                samples.push(serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?);
            }
        }
    }
    let r = Report {
        schema_version: 1,
        experiment: "MISER-EXP-005".into(),
        scope: "native-borrowed-access-first-eight".into(),
        source_revision: SOURCE.into(),
        catalog_sha256: CATALOG_SHA256.into(),
        rt_sha256: RT_SHA.into(),
        toi_sha256: TOI_SHA.into(),
        realtime_season_context:
            "20252026 regular supplied by cache path; rows contain no seasonId".into(),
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
        repetitions,
        direct_handle_bytes: size_of::<&SeasonStats>(),
        eager_handle_bytes: size_of::<View<'_>>(),
        lazy_handle_bytes: size_of::<RowRef<'_>>(),
        current_player_view_bytes: size_of::<PlayerView<'_>>(),
        proposed_player_view_bytes: size_of::<PlayerRef<'_>>(),
        samples,
    };
    validate(&r)?;
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&args[5])
        .map_err(|e| e.to_string())?
        .write_all((serde_json::to_string_pretty(&r).map_err(|e| e.to_string())? + "\n").as_bytes())
        .map_err(|e| e.to_string())?;
    println!(
        "Actual cached payloads and full row/query parity verified; saved {}",
        args[5]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lazy_handles_preserve_zero_absence_and_every_payload_field() {
        let mut row = SeasonStatsBuilder::new(
            PlayerId(1),
            Season(20252026),
            SeasonType::Regular,
            Position::Center,
        )
        .with_totals(StatTotals {
            gp: 10,
            ..Default::default()
        })
        .add_team_stint(TeamStint {
            team: TeamAbbr("OLD".into()),
            started: None,
            ended: None,
            gp: 10,
            goals: 0,
            assists: 0,
            points: 0,
            goalie: None,
        })
        .try_build()
        .unwrap();
        parity(std::slice::from_ref(&row)).unwrap();
        enrich(std::slice::from_mut(&mut row), "dense-stress-synthetic").unwrap();
        row.realtime.as_mut().unwrap().hits = 0;
        row.time_on_ice.as_mut().unwrap().ot_time_on_ice_sec = Some(0);
        parity(&[row]).unwrap();
    }
    fn fixture() -> Value {
        let allocation = json!({"retained_requested_bytes":10,"peak_requested_bytes":20,"allocation_calls":1,"cumulative_requested_bytes":30,"elapsed_ns":1});
        let query = |profile| json!({"profile":profile,"allocation":{"retained_requested_bytes":0,"peak_requested_bytes":10,"allocation_calls":1,"cumulative_requested_bytes":20,"elapsed_ns":1},"checksum":7,"result_rows":1,"projection_sha256":"a".repeat(64)});
        let mut samples = Vec::new();
        for case in ["base", "cached-reports"] {
            for variant in [
                "inline-direct",
                "sparse-eager",
                "sparse-lazy",
                "sparse-lazy",
                "sparse-eager",
                "inline-direct",
            ] {
                samples.push(json!({"variant":variant,"case":case,"rows":6304,"realtime_present":if case=="base"{0}else{910},"toi_present":if case=="base"{0}else{895},"construction":allocation,"normalized_sha256":"b".repeat(64),"queries":[query("hot-projection"),query("report-projection")]}));
            }
        }
        // Fabricated structural fixture, never experimental measurements.
        json!({"schema_version":1,"experiment":"MISER-EXP-005","scope":"native-borrowed-access-first-eight","source_revision":SOURCE,"catalog_sha256":CATALOG_SHA256,"rt_sha256":RT_SHA,"toi_sha256":TOI_SHA,"realtime_season_context":"20252026 regular supplied by cache path; rows contain no seasonId","adapter_lock_sha256":"c".repeat(64),"miser_revision":"d".repeat(40),"miser_dirty":false,"platform":"fixture","rustc":"rustc fixture","profile":"release","pointer_bits":64,"allocator":"std::alloc::System with requested-byte counters","repetitions":2,"direct_handle_bytes":8,"eager_handle_bytes":112,"lazy_handle_bytes":24,"current_player_view_bytes":24,"proposed_player_view_bytes":40,"samples":samples})
    }
    fn valid(value: Value) -> bool {
        serde_json::from_value(value).is_ok_and(|r| validate(&r).is_ok())
    }
    #[test]
    fn checker_rejects_wrong_occupancy_provenance_order_bounds_and_query_drift() {
        assert!(valid(fixture()));
        for (path, value) in [
            ("/rt_sha256", json!("f".repeat(64))),
            ("/samples/1/variant", json!("sparse-lazy")),
            ("/samples/7/realtime_present", json!(933)),
            ("/samples/7/toi_present", json!(933)),
            ("/samples/1/normalized_sha256", json!("f".repeat(64))),
            ("/samples/1/construction/peak_requested_bytes", json!(9)),
            ("/samples/1/queries/0/checksum", json!(8)),
            (
                "/samples/1/queries/1/projection_sha256",
                json!("f".repeat(64)),
            ),
            ("/samples/1/queries/0/result_rows", json!(0)),
            (
                "/samples/1/queries/0/allocation/retained_requested_bytes",
                json!(1),
            ),
            (
                "/samples/1/queries/0/allocation/peak_requested_bytes",
                json!(21),
            ),
            ("/samples/1/queries", json!([])),
        ] {
            let mut r = fixture();
            *r.pointer_mut(path).unwrap() = value;
            assert!(!valid(r), "{path}");
        }
        let mut r = fixture();
        r["unknown_field"] = json!(1);
        assert!(!valid(r));
        let mut r = fixture();
        r["samples"][1]["queries"][0]["allocation"]["elapsed_ns"] = json!(1000000);
        assert!(valid(r)); // No speed threshold.
    }
    #[test]
    fn lazy_reference_borrows_store_not_temporary_lookup_key() {
        let row = SeasonStatsBuilder::new(
            PlayerId(1),
            Season(20252026),
            SeasonType::Regular,
            Position::Center,
        )
        .with_totals(StatTotals::default())
        .add_team_stint(TeamStint {
            team: TeamAbbr("OLD".into()),
            started: None,
            ended: None,
            gp: 0,
            goals: 0,
            assists: 0,
            points: 0,
            goalie: None,
        })
        .try_build()
        .unwrap();
        let store = Sparse::build(std::slice::from_ref(&row)).unwrap();
        let reference = {
            let temporary_key = key(&row);
            lazy(&store, &temporary_key)
        };
        assert_eq!(reference.key(), key(&row));
        assert_eq!(reference.full().materialize(), row);
    }
}
