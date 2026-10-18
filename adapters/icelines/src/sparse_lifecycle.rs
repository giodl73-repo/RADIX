//! EXP-006: dense mutable ownership, separate from immutable EXP-004/005.
use super::*;
use std::{collections::VecDeque, io::Write};
type Window = (Season, SeasonType);
fn hot_key(row: &Hot) -> Key {
    (row.player_id, row.season, row.season_type)
}
struct Owned<T> {
    owner: usize,
    value: T,
}
fn owned_put<T>(table: &mut Vec<Owned<T>>, owner: usize, value: Option<T>) -> Option<NonZeroU32> {
    value.map(|value| {
        let slot = next_slot(table.len()).expect("all slot lengths prechecked");
        table.push(Owned { owner, value });
        slot
    })
}
fn owned_get<T>(table: &[Owned<T>], slot: Option<NonZeroU32>) -> Option<&T> {
    slot.map(|s| &table[s.get() as usize - 1].value)
}
fn checked_after_remove(len: usize, remove: bool, present: bool) -> Result<(), String> {
    let len = len
        .checked_sub(usize::from(remove))
        .ok_or("invalid removed slot count")?;
    if present {
        next_slot(len)?;
    }
    Ok(())
}
macro_rules! mutable_tables {
    ($($field:ident:$ty:ty),+ $(,)?) => {
        #[derive(Default)]
        pub(super) struct OwnedTables { $($field:Vec<Owned<$ty>>,)+ }
        impl OwnedTables {
            fn precheck(&self,row:&SeasonStats,old:Option<&Slots>)->Result<(),String> {
                $(checked_after_remove(self.$field.len(),old.is_some_and(|s|s.$field.is_some()),row.$field.is_some())?;)+
                Ok(())
            }
            fn pack(&mut self,owner:usize,row:SeasonStats)->Hot {
                let SeasonStats {player_id,season,season_type,position,sweater_number,team_stints,totals,$($field,)+}=row;
                Hot {player_id,season,season_type,position,sweater_number,team_stints,totals,
                    slots:Slots {$($field:owned_put(&mut self.$field,owner,$field),)+}}
            }
            fn release(&mut self,rows:&mut [Hot],owner:usize) {
                $(if let Some(slot)=rows[owner].slots.$field.take() {
                    let index=slot.get() as usize-1;
                    self.$field.swap_remove(index); // drops the removed owned value, including strings
                    if let Some(moved)=self.$field.get(index) {
                        rows[moved.owner].slots.$field=Some(slot);
                    }
                })+
            }
            fn moved_row(&mut self,row:&Hot,new_owner:usize) {
                $(if let Some(slot)=row.slots.$field {
                    self.$field[slot.get() as usize-1].owner=new_owner;
                })+
            }
            pub(super) fn view<'a>(&'a self,row:&'a Hot)->View<'a> {
                View {player_id:row.player_id,season:row.season,season_type:row.season_type,
                    position:row.position,sweater_number:row.sweater_number,team_stints:&row.team_stints,totals:&row.totals,
                    $($field:owned_get(&self.$field,row.slots.$field),)+}
            }
            $(pub(super) fn $field<'a>(&'a self,row:&Hot)->Option<&'a $ty> {
                owned_get(&self.$field,row.slots.$field)
            })+
            fn counts(&self)->[usize;8] {[$(self.$field.len(),)+]}
            fn capacities(&self)->[usize;8] {[$(self.$field.capacity(),)+]}
            fn capacity_bytes(&self)->usize {0 $(+self.$field.capacity()*size_of::<Owned<$ty>>())+}
            fn validate(&self,rows:&[Hot])->Result<(),String> {
                $(for (index,payload) in self.$field.iter().enumerate() {
                    let row=rows.get(payload.owner).ok_or("payload owner outside rows")?;
                    if row.slots.$field!=Some(next_slot(index)?) {return Err("moved payload slot not repaired".into());}
                }
                for (owner,row) in rows.iter().enumerate() {
                    if let Some(slot)=row.slots.$field {
                        if self.$field.get(slot.get() as usize-1).is_none_or(|p|p.owner!=owner) {
                            return Err("row slot has wrong payload owner".into());
                        }
                    }
                })+
                Ok(())
            }
        }
    }
}
mutable_tables! {
    realtime:RealtimeStats,advanced:AdvancedStats,goalie:GoalieSeasonStats,
    time_on_ice:TimeOnIceStats,goals_for_against:GoalsForAgainstStats,
    goalie_advanced:GoalieAdvancedStats,goalie_saves_by_strength:GoalieSavesByStrengthStats,goalie_bios:GoalieBios,
}
#[derive(Default)]
pub(super) struct MutableSparse {
    rows: Vec<Hot>,
    index: HashMap<Key, usize>,
    tables: OwnedTables,
}
#[derive(Default)]
pub(super) struct MutableInline {
    pub(super) rows: Vec<SeasonStats>,
    pub(super) index: HashMap<Key, usize>,
}
pub(super) trait Mutable {
    fn upsert(&mut self, row: SeasonStats) -> Result<(), String>;
    fn remove(&mut self, key: &Key) -> bool;
    fn len(&self) -> usize;
    fn row_key(&self, index: usize) -> Key;
    fn view(&self, index: usize) -> View<'_>;
    fn lookup(&self, key: &Key) -> Option<View<'_>>;
    fn borrow(&self, key: &Key) -> Option<access::RowRef<'_>>;
    fn validate(&self) -> Result<(), String>;
    fn payload_counts(&self) -> [usize; 8];
    fn capacities(&self) -> [usize; 8];
    fn row_capacity(&self) -> usize;
    fn payload_capacity_bytes(&self) -> usize;
    fn evict(&mut self, window: Window) {
        let mut i = 0;
        while i < self.len() {
            let key = self.row_key(i);
            if (key.1, key.2) == window {
                self.remove(&key);
            } else {
                i += 1;
            }
        }
    }
}
impl Mutable for MutableSparse {
    fn upsert(&mut self, row: SeasonStats) -> Result<(), String> {
        let key = key(&row);
        let index = self.index.get(&key).copied().unwrap_or(self.rows.len());
        // Every fallible slot-width check happens before releasing old values.
        // OOM/panic rollback is not promised, matching ordinary Vec/HashMap use.
        self.tables
            .precheck(&row, self.rows.get(index).map(|r| &r.slots))?;
        if index < self.rows.len() {
            self.tables.release(&mut self.rows, index);
            self.rows[index] = self.tables.pack(index, row);
        } else {
            self.rows.push(self.tables.pack(index, row));
            self.index.insert(key, index);
        }
        Ok(())
    }
    fn remove(&mut self, key: &Key) -> bool {
        let Some(index) = self.index.remove(key) else {
            return false;
        };
        self.tables.release(&mut self.rows, index);
        self.rows.swap_remove(index);
        if let Some(moved) = self.rows.get(index) {
            self.index.insert(hot_key(moved), index);
            self.tables.moved_row(moved, index);
        }
        true
    }
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn row_key(&self, index: usize) -> Key {
        hot_key(&self.rows[index])
    }
    fn view(&self, index: usize) -> View<'_> {
        self.tables.view(&self.rows[index])
    }
    fn lookup(&self, key: &Key) -> Option<View<'_>> {
        self.index.get(key).map(|&i| self.view(i))
    }
    fn borrow(&self, key: &Key) -> Option<access::RowRef<'_>> {
        self.index
            .get(key)
            .map(|&i| access::RowRef::Mutable(&self.rows[i], &self.tables))
    }
    fn validate(&self) -> Result<(), String> {
        if self.index.len() != self.rows.len() {
            return Err("sparse row/index length mismatch".into());
        }
        for (i, row) in self.rows.iter().enumerate() {
            if self.index.get(&hot_key(row)) != Some(&i) {
                return Err("swapped row index not repaired".into());
            }
        }
        self.tables.validate(&self.rows)
    }
    fn payload_counts(&self) -> [usize; 8] {
        self.tables.counts()
    }
    fn capacities(&self) -> [usize; 8] {
        self.tables.capacities()
    }
    fn row_capacity(&self) -> usize {
        self.rows.capacity()
    }
    fn payload_capacity_bytes(&self) -> usize {
        self.tables.capacity_bytes()
    }
}
impl Mutable for MutableInline {
    fn upsert(&mut self, row: SeasonStats) -> Result<(), String> {
        if let Some(&index) = self.index.get(&key(&row)) {
            self.rows[index] = row;
        } else {
            self.index.insert(key(&row), self.rows.len());
            self.rows.push(row);
        }
        Ok(())
    }
    fn remove(&mut self, key: &Key) -> bool {
        let Some(index) = self.index.remove(key) else {
            return false;
        };
        self.rows.swap_remove(index);
        if let Some(row) = self.rows.get(index) {
            self.index.insert(super::key(row), index);
        }
        true
    }
    fn len(&self) -> usize {
        self.rows.len()
    }
    fn row_key(&self, index: usize) -> Key {
        key(&self.rows[index])
    }
    fn view(&self, index: usize) -> View<'_> {
        View::inline(&self.rows[index])
    }
    fn lookup(&self, key: &Key) -> Option<View<'_>> {
        self.index.get(key).map(|&i| self.view(i))
    }
    fn borrow(&self, key: &Key) -> Option<access::RowRef<'_>> {
        self.index
            .get(key)
            .map(|&i| access::RowRef::Inline(&self.rows[i]))
    }
    fn validate(&self) -> Result<(), String> {
        if self.index.len() != self.rows.len() {
            return Err("inline row/index length mismatch".into());
        }
        for (i, row) in self.rows.iter().enumerate() {
            if self.index.get(&key(row)) != Some(&i) {
                return Err("inline row index mismatch".into());
            }
        }
        Ok(())
    }
    fn payload_counts(&self) -> [usize; 8] {
        let mut counts = [0; 8];
        for r in &self.rows {
            for (c, present) in counts.iter_mut().zip([
                r.realtime.is_some(),
                r.advanced.is_some(),
                r.goalie.is_some(),
                r.time_on_ice.is_some(),
                r.goals_for_against.is_some(),
                r.goalie_advanced.is_some(),
                r.goalie_saves_by_strength.is_some(),
                r.goalie_bios.is_some(),
            ]) {
                *c += usize::from(present);
            }
        }
        counts
    }
    fn capacities(&self) -> [usize; 8] {
        [0; 8]
    }
    fn row_capacity(&self) -> usize {
        self.rows.capacity()
    }
    fn payload_capacity_bytes(&self) -> usize {
        0
    }
}
pub(super) fn snapshot(store: &impl Mutable) -> Result<Vec<u8>, String> {
    let mut rows: Vec<_> = (0..store.len()).map(|i| store.view(i)).collect();
    rows.sort_by_key(|r| (r.player_id, r.season, r.season_type));
    serde_json::to_vec(&rows).map_err(|e| e.to_string())
}
pub(super) struct Input {
    window: Window,
    base: Vec<SeasonStats>,
    rich: Vec<SeasonStats>,
}
pub(super) fn inputs(root: &Path) -> Result<Vec<Input>, String> {
    stints::corpus(root)?
        .iter()
        .map(|package| {
            let base = normalized_rows(std::slice::from_ref(package))?;
            let mut rich = base.clone();
            enrich(&mut rich, "rich-synthetic")?;
            Ok(Input {
                window: (Season(package.season), package.season_type),
                base,
                rich,
            })
        })
        .collect()
}
fn refresh(store: &mut impl Mutable, input: &Input) -> Result<(), String> {
    for rows in [&input.base, &input.rich, &input.base, &input.rich] {
        for row in rows {
            store.upsert(row.clone())?;
        }
    }
    Ok(())
}
pub(super) fn parity(input: &[Input]) -> Result<String, String> {
    let mut a = MutableInline::default();
    let mut b = MutableSparse::default();
    let mut windows = VecDeque::new();
    for package in input {
        // Check after each transition, including payload removal back to base.
        for rows in [&package.base, &package.rich, &package.base, &package.rich] {
            for row in rows {
                a.upsert(row.clone())?;
                b.upsert(row.clone())?;
            }
            a.validate()?;
            b.validate()?;
            if snapshot(&a)? != snapshot(&b)? || a.payload_counts() != b.payload_counts() {
                return Err("full transition parity failed".into());
            }
            for row in rows {
                if b.borrow(&key(row))
                    .ok_or("missing refreshed key")?
                    .full()
                    .materialize()
                    != *row
                {
                    return Err("refreshed keyed fields differ".into());
                }
            }
        }
        windows.push_back(package.window);
        if windows.len() > 8 {
            let window = windows.pop_front().unwrap();
            a.evict(window);
            b.evict(window);
            for row in input
                .iter()
                .find(|p| p.window == window)
                .unwrap()
                .base
                .iter()
            {
                if a.borrow(&key(row)).is_some() || b.borrow(&key(row)).is_some() {
                    return Err("evicted key remains readable".into());
                }
            }
        }
        a.validate()?;
        b.validate()?;
        if snapshot(&a)? != snapshot(&b)? {
            return Err("full window-eviction parity failed".into());
        }
    }
    Ok(hash(&snapshot(&a)?))
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    cycle: usize,
    packages: usize,
    windows: usize,
    rows: usize,
    retained_requested_bytes: u64,
    row_capacity: usize,
    payload_counts: [usize; 8],
    payload_capacities: [usize; 8],
    payload_capacity_bytes: usize,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    variant: String,
    cycles: usize,
    updates: usize,
    allocation: Allocation,
    final_sha256: String,
    after_drop_requested_bytes: u64,
    observations: Vec<Observation>,
}
fn sweep<S: Mutable + Default>(input: &[Input], variant: &str) -> Result<Sample, String> {
    // Excluded reporting buffer is preallocated once; pushing checkpoints allocates nothing.
    let mut observations = Vec::with_capacity(input.len() * 4);
    let baseline = allocator::live_requested_bytes();
    let scope = allocator::Scope::start();
    let start = Instant::now();
    let mut store = S::default();
    let mut windows = VecDeque::with_capacity(9);
    let mut updates = 0;
    for cycle in 0..4 {
        for (package, input) in input.iter().enumerate() {
            refresh(&mut store, input)?;
            updates += input.base.len() * 4;
            if let Some(position) = windows.iter().position(|w| *w == input.window) {
                windows.remove(position);
            }
            windows.push_back(input.window);
            if windows.len() > 8 {
                store.evict(windows.pop_front().unwrap());
            }
            observations.push(Observation {
                cycle,
                packages: package + 1,
                windows: windows.len(),
                rows: store.len(),
                retained_requested_bytes: allocator::live_requested_bytes()
                    .checked_sub(baseline)
                    .ok_or("negative measured live bytes")?,
                row_capacity: store.row_capacity(),
                payload_counts: store.payload_counts(),
                payload_capacities: store.capacities(),
                payload_capacity_bytes: store.payload_capacity_bytes(),
            });
        }
    }
    let elapsed_ns = start
        .elapsed()
        .as_nanos()
        .try_into()
        .map_err(|_| "time overflow")?;
    let (
        retained_requested_bytes,
        peak_requested_bytes,
        allocation_calls,
        cumulative_requested_bytes,
    ) = scope.finish();
    // Full semantics and invariants are outside timing/allocation scope; temporary
    // buffers are dropped before the final baseline comparison.
    store.validate()?;
    let final_digest = Sha256::digest(snapshot(&store)?);
    drop(store);
    drop(windows);
    // Digest is fixed-size stack data. Allocate its reporting String only after
    // observing release, so no reporting-byte subtraction can conceal an owner.
    let after_drop_requested_bytes = allocator::live_requested_bytes()
        .checked_sub(baseline)
        .ok_or("negative post-drop bytes")?;
    let final_sha256 = format!("{final_digest:x}");
    Ok(Sample {
        variant: variant.into(),
        cycles: 4,
        updates,
        allocation: Allocation {
            retained_requested_bytes,
            peak_requested_bytes,
            allocation_calls,
            cumulative_requested_bytes,
            elapsed_ns,
        },
        final_sha256,
        after_drop_requested_bytes,
        observations,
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
    adapter_lock_sha256: String,
    miser_revision: String,
    miser_dirty: bool,
    platform: String,
    rustc: String,
    profile: String,
    pointer_bits: u32,
    allocator: String,
    repetitions: usize,
    parity_rows: usize,
    owner_entry_bytes: [usize; 8],
    samples: Vec<Sample>,
}
fn validate(r: &Report) -> Result<(), String> {
    let hex = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit());
    if r.schema_version != 1
        || r.experiment != "MISER-EXP-006"
        || r.scope != "native-mutable-row-window-refresh-harness"
        || r.source_revision != SOURCE
        || r.catalog_sha256 != CATALOG_SHA256
        || !hex(&r.adapter_lock_sha256, 64)
        || !hex(&r.miser_revision, 40)
        || !(2..=10).contains(&r.repetitions)
        || r.samples.len() != r.repetitions * 2
        || r.parity_rows != 48674
        || ![32, 64].contains(&r.pointer_bits)
        || r.platform.is_empty()
        || !r.rustc.starts_with("rustc ")
        || !["debug", "release"].contains(&r.profile.as_str())
        || r.allocator != "std::alloc::System with requested-byte counters"
        || r.owner_entry_bytes.contains(&0)
    {
        return Err("invalid lifecycle provenance/workload".into());
    }
    let first = &r.samples[0];
    for (round, pair) in r.samples.chunks_exact(2).enumerate() {
        let order = if round % 2 == 0 {
            ["inline", "sparse"]
        } else {
            ["sparse", "inline"]
        };
        for (s, variant) in pair.iter().zip(order) {
            let a = &s.allocation;
            if s.variant != variant
                || s.cycles != 4
                || s.updates != 48674 * 16
                || s.observations.len() != 300
                || s.after_drop_requested_bytes != 0
                || !hex(&s.final_sha256, 64)
                || s.final_sha256 != first.final_sha256
                || a.retained_requested_bytes > a.peak_requested_bytes
                || a.peak_requested_bytes > a.cumulative_requested_bytes
            {
                return Err("invalid lifecycle order, bounds or release outcome".into());
            }
            for (i, o) in s.observations.iter().enumerate() {
                let reference = &first.observations[i];
                if o.cycle != i / 75
                    || o.packages != i % 75 + 1
                    || o.windows != usize::min(8, i + 1)
                    || o.rows == 0
                    || o.rows > o.row_capacity
                    || o.rows != reference.rows
                    || o.payload_counts != reference.payload_counts
                    || o.retained_requested_bytes > a.peak_requested_bytes
                    || o.payload_counts.iter().any(|&n| n > o.rows)
                {
                    return Err("invalid checkpoint workload or payload ownership counts".into());
                }
                if variant == "sparse" {
                    let capacity_bytes = o
                        .payload_capacities
                        .iter()
                        .zip(r.owner_entry_bytes)
                        .try_fold(0usize, |sum, (n, size)| {
                            n.checked_mul(size).and_then(|bytes| sum.checked_add(bytes))
                        });
                    if o.payload_counts
                        .iter()
                        .zip(o.payload_capacities)
                        .any(|(&n, c)| n > c)
                        || capacity_bytes != Some(o.payload_capacity_bytes)
                        || o.payload_capacity_bytes as u64 > o.retained_requested_bytes
                    {
                        return Err("invalid sparse table capacity accounting".into());
                    }
                } else if o.payload_capacities != [0; 8] || o.payload_capacity_bytes != 0 {
                    return Err("inline sparse-table metadata".into());
                }
            }
            if s.observations.last().unwrap().retained_requested_bytes != a.retained_requested_bytes
            {
                return Err("last checkpoint differs from retained allocation".into());
            }
        }
    }
    Ok(())
}
pub(super) fn run(args: &[String]) -> Result<(), String> {
    if args.len() == 2 && args[0] == "validate-lifecycle" {
        let r = serde_json::from_slice(&fs::read(&args[1]).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        validate(&r)?;
        println!("Lifecycle report order, capacity, ownership counts and drop outcomes valid.");
        return Ok(());
    }
    if args.len() == 3 && args[0] == "__lifecycle" {
        let input = inputs(Path::new(&args[1]))?;
        let sample = match args[2].as_str() {
            "inline" => sweep::<MutableInline>(&input, "inline")?,
            "sparse" => sweep::<MutableSparse>(&input, "sparse")?,
            _ => return Err("unknown lifecycle variant".into()),
        };
        println!(
            "{}",
            serde_json::to_string(&sample).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    if args.len() != 4 || args[0] != "lifecycle" {
        return Err("usage: lifecycle CORPUS REPS NEW_REPORT | validate-lifecycle REPORT".into());
    }
    let repetitions: usize = args[2].parse().map_err(|_| "invalid repetitions")?;
    if !(2..=10).contains(&repetitions) || Path::new(&args[3]).exists() {
        return Err("repetitions must be 2..=10; output must be new".into());
    }
    let input = inputs(Path::new(&args[1]))?;
    let expected = parity(&input)?;
    let mut samples = Vec::new();
    for round in 0..repetitions {
        let order = if round % 2 == 0 {
            ["inline", "sparse"]
        } else {
            ["sparse", "inline"]
        };
        for variant in order {
            let output = Command::new(env::current_exe().map_err(|e| e.to_string())?)
                .args(["__lifecycle", &args[1], variant])
                .output()
                .map_err(|e| e.to_string())?;
            if !output.status.success() {
                return Err(String::from_utf8_lossy(&output.stderr).into());
            }
            let sample: Sample =
                serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
            if sample.final_sha256 != expected {
                return Err("measured final fields differ from preflight".into());
            }
            samples.push(sample);
        }
    }
    let r = Report {
        schema_version: 1,
        experiment: "MISER-EXP-006".into(),
        scope: "native-mutable-row-window-refresh-harness".into(),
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
        repetitions,
        parity_rows: 48674,
        owner_entry_bytes: [
            size_of::<Owned<RealtimeStats>>(),
            size_of::<Owned<AdvancedStats>>(),
            size_of::<Owned<GoalieSeasonStats>>(),
            size_of::<Owned<TimeOnIceStats>>(),
            size_of::<Owned<GoalsForAgainstStats>>(),
            size_of::<Owned<GoalieAdvancedStats>>(),
            size_of::<Owned<GoalieSavesByStrengthStats>>(),
            size_of::<Owned<GoalieBios>>(),
        ],
        samples,
    };
    validate(&r)?;
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&args[3])
        .map_err(|e| e.to_string())?
        .write_all((serde_json::to_string_pretty(&r).map_err(|e| e.to_string())? + "\n").as_bytes())
        .map_err(|e| e.to_string())?;
    println!(
        "Full refresh/eviction parity and repeated lifecycle samples saved to {}",
        args[3]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(id: u32) -> SeasonStats {
        SeasonStatsBuilder::new(
            PlayerId(id),
            Season(20252026),
            SeasonType::Regular,
            Position::Center,
        )
        .with_totals(StatTotals::default())
        .add_team_stint(TeamStint {
            team: TeamAbbr(format!("OLD{id}")),
            started: None,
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
    fn assert_parity(a: &MutableInline, b: &MutableSparse) {
        a.validate().unwrap();
        b.validate().unwrap();
        assert_eq!(snapshot(a).unwrap(), snapshot(b).unwrap());
        assert_eq!(a.payload_counts(), b.payload_counts());
        for row in &a.rows {
            assert_eq!(b.borrow(&key(row)).unwrap().full().materialize(), *row);
        }
    }
    #[test]
    fn refresh_remove_swap_repair_and_type_specific_window_eviction_match_reference() {
        let mut a = MutableInline::default();
        let mut b = MutableSparse::default();
        let mut seed = 42u64;
        for step in 0..1200 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut row = row(((seed >> 32) % 17) as u32);
            if step % 2 == 0 {
                row.season_type = SeasonType::Playoff;
            }
            if step % 3 == 0 {
                row.season = Season(20242025);
            }
            if step % 5 != 0 {
                enrich(std::slice::from_mut(&mut row), "dense-stress-synthetic").unwrap();
            }
            row.totals.plus_minus = -step;
            match step % 11 {
                0 => {
                    assert_eq!(a.remove(&key(&row)), b.remove(&key(&row)));
                    assert!(b.lookup(&key(&row)).is_none());
                }
                1 => {
                    a.evict((row.season, row.season_type));
                    b.evict((row.season, row.season_type));
                }
                _ => {
                    a.upsert(row.clone()).unwrap();
                    b.upsert(row).unwrap();
                }
            }
            assert_parity(&a, &b);
        }
        while let Some(row) = a.rows.first() {
            let key = key(row);
            a.remove(&key);
            b.remove(&key);
            assert_parity(&a, &b);
        }
        assert_eq!(b.tables.counts(), [0; 8]);
        assert!(!b.remove(&key(&row(99))));
    }
    #[test]
    fn repeated_present_absent_refresh_retains_no_dead_payload_records() {
        let mut b = MutableSparse::default();
        let base = row(1);
        let mut rich = base.clone();
        enrich(std::slice::from_mut(&mut rich), "dense-stress-synthetic").unwrap();
        b.upsert(rich.clone()).unwrap();
        let capacity = b.tables.capacities();
        for _ in 0..1000 {
            b.upsert(base.clone()).unwrap();
            b.validate().unwrap();
            assert_eq!(b.tables.counts(), [0; 8]);
            b.upsert(rich.clone()).unwrap();
            b.validate().unwrap();
            assert_eq!(b.tables.counts(), [1; 8]);
            assert_eq!(b.tables.capacities(), capacity);
            assert_eq!(b.rows.len(), 1);
        }
        assert!(checked_after_remove(0, true, true).is_err());
        assert!(checked_after_remove(u32::MAX as usize, false, true).is_err());
        assert!(checked_after_remove(u32::MAX as usize, true, true).is_ok());
    }
    fn fixture() -> Value {
        let mut samples = Vec::new();
        for variant in ["inline", "sparse", "sparse", "inline"] {
            let observations:Vec<_>=(0..300).map(|i|json!({"cycle":i/75,"packages":i%75+1,"windows":usize::min(8,i+1),"rows":1,"retained_requested_bytes":1000,"row_capacity":1,"payload_counts":([1;8]),"payload_capacities":if variant=="sparse"{[1;8]}else{[0;8]},"payload_capacity_bytes":if variant=="sparse"{64}else{0}})).collect();
            samples.push(json!({"variant":variant,"cycles":4,"updates":48674*16,"allocation":{"retained_requested_bytes":1000,"peak_requested_bytes":2000,"allocation_calls":1,"cumulative_requested_bytes":3000,"elapsed_ns":1},"final_sha256":"a".repeat(64),"after_drop_requested_bytes":0,"observations":observations}));
        }
        // Fabricated checker fixture, not experimental evidence.
        json!({"schema_version":1,"experiment":"MISER-EXP-006","scope":"native-mutable-row-window-refresh-harness","source_revision":SOURCE,"catalog_sha256":CATALOG_SHA256,"adapter_lock_sha256":"b".repeat(64),"miser_revision":"c".repeat(40),"miser_dirty":false,"platform":"fixture","rustc":"rustc fixture","profile":"release","pointer_bits":64,"allocator":"std::alloc::System with requested-byte counters","repetitions":2,"parity_rows":48674,"owner_entry_bytes":([8;8]),"samples":samples})
    }
    fn valid(v: Value) -> bool {
        serde_json::from_value(v).is_ok_and(|r| validate(&r).is_ok())
    }
    #[test]
    fn checker_rejects_release_parity_order_capacity_overflow_and_checkpoint_drift() {
        assert!(valid(fixture()));
        for (path, value) in [
            ("/samples/1/variant", json!("inline")),
            ("/samples/1/after_drop_requested_bytes", json!(1)),
            ("/samples/1/final_sha256", json!("f".repeat(64))),
            ("/samples/1/observations/1/payload_counts/0", json!(2)),
            ("/samples/1/observations/1/payload_capacities/0", json!(0)),
            (
                "/samples/1/observations/1/payload_capacity_bytes",
                json!(65),
            ),
            (
                "/samples/1/observations/1/payload_capacities/0",
                json!(usize::MAX),
            ),
            ("/samples/1/observations/1/windows", json!(9)),
            ("/samples/1/observations/1/cycle", json!(4)),
            (
                "/samples/1/observations/1/retained_requested_bytes",
                json!(3000),
            ),
            (
                "/samples/1/observations/299/retained_requested_bytes",
                json!(999),
            ),
            ("/samples/1/observations", json!([])),
        ] {
            let mut r = fixture();
            *r.pointer_mut(path).unwrap() = value;
            assert!(!valid(r), "{path}");
        }
        let mut r = fixture();
        r["unknown"] = json!(1);
        assert!(!valid(r));
    }
}
