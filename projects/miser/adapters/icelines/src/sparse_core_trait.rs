//! Shared actual-core binding; no domain formulas or storage copies.
use super::*;
use access::{Read, RowRef};
use icelines_core::SeasonStatsRead;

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
