//! Actual consumer catalog over the existing mutable owner-table implementation.
//! Compiled only by the separately pinned icelines-read manifest/build script.
use super::*;
use access::{Read, RowRef};
use icelines_core::{
    SeasonStatsRead,
    stats_catalog::{StatId, parse_filter_expr},
};
use lifecycle::{Mutable, MutableInline, MutableSparse};
use std::{collections::VecDeque, io::Write};

const CONSUMER: &str = "fdd9f9b9cbc5bafc7d88b53536ed4a7706118d2c";
const FILTERS: [&str; 8] = [
    "points>=20",
    "games>=10 AND points>=20",
    "goals>=10 OR assists>=20",
    "NOT points>=20",
    "hits>=1",
    "total-toi>=300",
    "save-pct>=0.9",
    "points>=0",
];

macro_rules! payload_reads {
    ($($field:ident: $ty:ty),+ $(,)?) => {
        $(fn $field(&self) -> Option<&$ty> { (*self).$field() })+
    };
}
impl SeasonStatsRead for RowRef<'_> {
    fn player_id(&self) -> PlayerId {
        Read::key(self).0
    }
    fn season(&self) -> Season {
        Read::key(self).1
    }
    fn season_type(&self) -> SeasonType {
        Read::key(self).2
    }
    fn position(&self) -> Position {
        (*self).position()
    }
    fn sweater_number(&self) -> Option<u32> {
        (*self).sweater_number()
    }
    fn totals(&self) -> &StatTotals {
        Read::totals(self)
    }
    fn team_stints(&self) -> &[TeamStint] {
        Read::stints(self)
    }
    payload_reads! {
        realtime:RealtimeStats, advanced:AdvancedStats, goalie:GoalieSeasonStats,
        time_on_ice:TimeOnIceStats, goals_for_against:GoalsForAgainstStats,
        goalie_advanced:GoalieAdvancedStats, goalie_saves_by_strength:GoalieSavesByStrengthStats,
        goalie_bios:GoalieBios,
    }
}

fn typed_view(read: &impl SeasonStatsRead) -> View<'_> {
    View {
        player_id: read.player_id(),
        season: read.season(),
        season_type: read.season_type(),
        position: read.position(),
        sweater_number: read.sweater_number(),
        totals: read.totals(),
        team_stints: read.team_stints(),
        realtime: read.realtime(),
        advanced: read.advanced(),
        goalie: read.goalie(),
        time_on_ice: read.time_on_ice(),
        goals_for_against: read.goals_for_against(),
        goalie_advanced: read.goalie_advanced(),
        goalie_saves_by_strength: read.goalie_saves_by_strength(),
        goalie_bios: read.goalie_bios(),
    }
}

#[derive(Serialize)]
struct Checkpoint {
    label: String,
    rows: usize,
    catalog_cells: usize,
    sorted_catalogs: usize,
    filter_cells: usize,
    normalized_sha256: String,
}

fn check(
    a: &MutableInline,
    b: &MutableSparse,
    label: String,
    sorting: bool,
) -> Result<Checkpoint, String> {
    a.validate()?;
    b.validate()?;
    let bytes = lifecycle::snapshot(a)?;
    if bytes != lifecycle::snapshot(b)? {
        return Err(format!("{label}: full row JSON mismatch"));
    }
    let filters = FILTERS
        .iter()
        .map(|f| parse_filter_expr(f).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut keys: Vec<_> = a.rows.iter().map(key).collect();
    keys.sort();
    for k in &keys {
        let row = &a.rows[a.index[k]];
        let borrowed = b.borrow(k).ok_or("missing sparse key")?;
        if typed_view(&borrowed).materialize() != *row {
            return Err(format!("{label}: typed fields differ"));
        }
        for stat in StatId::all() {
            let expected = stat.read_from(row).map(f64::to_bits);
            let dynamic: &dyn SeasonStatsRead = &borrowed;
            if stat.read_from(&borrowed).map(f64::to_bits) != expected
                || stat.read_from(dynamic).map(f64::to_bits) != expected
            {
                return Err(format!("{label}: {} bits differ for {k:?}", stat.cli_key()));
            }
        }
        for f in &filters {
            if f.matches_read(row) != f.matches_read(&borrowed) {
                return Err(format!("{label}: boolean filter differs for {k:?}"));
            }
        }
    }
    if sorting {
        for stat in StatId::all() {
            // Identical full-key initial order preserves stable ties across seasons.
            let mut inline = keys.clone();
            let mut sparse = keys.clone();
            inline.sort_by(|x, y| stat.sort_read_cmp(&a.rows[a.index[x]], &a.rows[a.index[y]]));
            sparse.sort_by(|x, y| stat.sort_read_cmp(&b.borrow(x).unwrap(), &b.borrow(y).unwrap()));
            if inline != sparse {
                return Err(format!(
                    "{label}: {} full-key ordering differs",
                    stat.cli_key()
                ));
            }
        }
    }
    Ok(Checkpoint {
        label,
        rows: keys.len(),
        catalog_cells: keys.len() * StatId::all().len(),
        sorted_catalogs: if sorting { StatId::all().len() } else { 0 },
        filter_cells: keys.len() * filters.len(),
        normalized_sha256: hash(&bytes),
    })
}
fn add(a: &mut MutableInline, b: &mut MutableSparse, rows: &[SeasonStats]) -> Result<(), String> {
    for row in rows {
        a.upsert(row.clone())?;
        b.upsert(row.clone())?;
    }
    Ok(())
}
fn cached_states(base: &[SeasonStats], cached: &[SeasonStats]) -> Result<Vec<Checkpoint>, String> {
    let mut a = MutableInline::default();
    let mut b = MutableSparse::default();
    let mut out = Vec::new();
    add(&mut a, &mut b, base)?;
    out.push(check(&a, &b, "cached/base".into(), true)?);
    add(&mut a, &mut b, cached)?;
    out.push(check(&a, &b, "cached/refresh".into(), true)?);
    for row in cached.iter().step_by(7) {
        let k = key(row);
        if !a.remove(&k) || !b.remove(&k) || b.borrow(&k).is_some() {
            return Err("remove failed".into());
        }
    }
    out.push(check(&a, &b, "cached/remove".into(), true)?);
    add(&mut a, &mut b, cached)?;
    out.push(check(&a, &b, "cached/restore".into(), true)?);
    let window = (cached[0].season, cached[0].season_type);
    a.evict(window);
    b.evict(window);
    for row in cached
        .iter()
        .filter(|r| (r.season, r.season_type) == window)
    {
        if a.borrow(&key(row)).is_some() || b.borrow(&key(row)).is_some() {
            return Err("evicted key readable".into());
        }
    }
    out.push(check(&a, &b, "cached/evict".into(), true)?);
    add(&mut a, &mut b, cached)?;
    out.push(check(&a, &b, "cached/restore-window".into(), true)?);
    Ok(out)
}

pub(super) fn run(args: &[String]) -> Result<(), String> {
    if args.len() != 5 || args[0] != "core-read" {
        return Err("usage: miser-icelines-read core-read CORPUS REALTIME TOI NEW_REPORT.json (historical report commands intentionally unavailable)".into());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let root_text = root.to_str().ok_or("non-UTF8 lab path")?;
    if !text_command(&["git", "-C", root_text, "status", "--porcelain"])?.is_empty() {
        return Err("commit and clean MISER before recording evidence".into());
    }
    if Path::new(&args[4]).exists() {
        return Err("report already exists".into());
    }
    let packages = stints::corpus(Path::new(&args[1]))?;
    let base = access::rows(
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
        "base",
    )?;
    let cached = access::rows(
        Path::new(&args[1]),
        Path::new(&args[2]),
        Path::new(&args[3]),
        "cached-reports",
    )?;
    let mut checkpoints = cached_states(&base, &cached)?;
    let mut a = MutableInline::default();
    let mut b = MutableSparse::default();
    let mut windows = VecDeque::new();
    let mut normalized_rows_count = 0;
    for (i, package) in packages.iter().enumerate() {
        let rows = normalized_rows(std::slice::from_ref(package))?;
        normalized_rows_count += rows.len();
        add(&mut a, &mut b, &rows)?;
        windows.push_back((Season(package.season), package.season_type));
        if windows.len() > 8 {
            let window = windows.pop_front().unwrap();
            a.evict(window);
            b.evict(window);
            if (0..b.len()).any(|j| {
                let k = b.row_key(j);
                (k.1, k.2) == window
            }) {
                return Err("sweep eviction failed".into());
            }
        }
        checkpoints.push(check(
            &a,
            &b,
            format!("base-package-{}", i + 1),
            i + 1 == packages.len(),
        )?);
    }
    let report = json!({"schema_version":1,"scope":"native-actual-core-catalog-mutable-parity",
        "consumer_revision":CONSUMER,"miser_revision":text_command(&["git","-C",root_text,"rev-parse","HEAD"])?,
        "adapter_manifest_sha256":hash(include_bytes!("../../icelines-read/Cargo.toml")),
        "adapter_lock_sha256":hash(include_bytes!("../../icelines-read/Cargo.lock")),
        "catalog_sha256":CATALOG_SHA256,"rt_sha256":access::RT_SHA,"toi_sha256":access::TOI_SHA,
        "rustc":text_command(&["rustc","--version"])?,"platform":env::consts::OS,"pointer_bits":usize::BITS,
        "profile":if cfg!(debug_assertions) {"debug"} else {"release"},"catalog_stats":StatId::all().len(),
        "packages":packages.len(),"normalized_rows":normalized_rows_count,"filters":FILTERS,
        "realtime_season_context":"20252026 regular inferred from cache path; realtime rows have no seasonId",
        "checkpoints":checkpoints,"boundary":"semantic parity only; no full executor/repository/WASM/browser adoption or resource measurement"});
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[4])
        .map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    println!("75-package actual-catalog parity and six cached-report mutation states passed.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_catalog_survives_all_payload_refresh_and_swap_removal() {
        let mut rows: Vec<_> = (1..=12)
            .map(|id| icelines_core::fixtures::stats(id, 20252026, "EDM").build())
            .collect();
        rows[0].position = Position::Goalie;
        rows[1].totals.gp = 0;
        let mut rich = rows.clone();
        enrich(&mut rich, "dense-stress-synthetic").unwrap();
        rich[2].advanced.as_mut().unwrap().xg = Some(1234.56789);
        rich[3].time_on_ice.as_mut().unwrap().ot_time_on_ice_sec = Some(0);
        let mut a = MutableInline::default();
        let mut b = MutableSparse::default();
        for (i, input) in [&rows, &rich, &rows, &rich].into_iter().enumerate() {
            add(&mut a, &mut b, input).unwrap();
            check(&a, &b, format!("synthetic-{i}"), true).unwrap();
        }
        cached_states(&rows, &rich).unwrap();
    }
}
