//! Diagnostic method marks link native layout to a draw, not to allocation stacks.
use super::{Event, Result, array, fail, unsigned};
use serde_json::{Value, json};
use std::collections::BTreeMap;
struct Span {
    start: u64,
    end: u64,
    tid: i64,
}
pub(super) struct Timeline {
    pid: u64,
    marks: BTreeMap<(u64, bool), (u64, i64)>,
    layouts: Vec<Span>,
}
impl Timeline {
    pub(super) fn new(pid: u64) -> Self {
        Self {
            pid,
            marks: BTreeMap::new(),
            layouts: Vec::new(),
        }
    }
    pub(super) fn observe(&mut self, e: &Event) -> Result<()> {
        if e.pid != self.pid {
            return Ok(());
        }
        if let Some(s) = e.name.strip_prefix("miser_viewport_draw_") {
            if !e.cat.split(',').any(|s| s == "blink.user_timing") {
                return Err(fail("draw marker has wrong category"));
            }
            let (id, edge) = s
                .rsplit_once('_')
                .ok_or_else(|| fail("invalid draw marker"))?;
            let id = id.parse::<u64>()?;
            let end = match edge {
                "begin" => false,
                "end" => true,
                _ => return Err(fail("invalid draw marker edge")),
            };
            if id == 0 || e.tid <= 0 || self.marks.insert((id, end), (e.ts, e.tid)).is_some() {
                return Err(fail("duplicate/invalid draw marker"));
            }
        } else if e.name == "Layout" {
            if e.ph != "X" {
                return Err(fail("unsupported native Layout format"));
            }
            let dur = unsigned(&e.dur)?;
            self.layouts.push(Span {
                start: e.ts,
                end: e
                    .ts
                    .checked_add(dur)
                    .ok_or_else(|| fail("layout timestamp overflow"))?,
                tid: e.tid,
            });
        }
        Ok(())
    }
    pub(super) fn analyze(self, report: &Value) -> Result<Value> {
        if report["experiment"] != "MISER-EXP-029"
            || report["diagnostic"] != true
            || report["acceptance_eligible"] != false
            || report["diagnostic_sampler_limit_ms"] != 300000
            || report["viewport_timing"]["overflow"] != false
        {
            return Err(fail("invalid diagnostic timing scope"));
        }
        let draws = array(&report["viewport_timing"]["draws"])?;
        if draws.len() < 97 || self.marks.len() != draws.len() * 2 {
            return Err(fail("incomplete draw marker matrix"));
        }
        let number = |v: &Value| {
            v.as_f64()
                .filter(|n| n.is_finite() && *n >= 0.)
                .ok_or_else(|| fail("invalid geometry clock"))
        };
        let mut rows = Vec::new();
        let mut spans = Vec::new();
        let mut previous_end = 0;
        for (index, d) in draws.iter().enumerate() {
            let id = unsigned(&d["id"])?;
            if id != index as u64 + 1
                || !d["parent"].is_null()
                || !d["error"].is_null()
                || d["mode"] != "scroll"
            {
                return Err(fail("invalid/nested draw identity"));
            }
            let (start, tid) = *self
                .marks
                .get(&(id, false))
                .ok_or_else(|| fail("missing begin marker"))?;
            let (end, end_tid) = *self
                .marks
                .get(&(id, true))
                .ok_or_else(|| fail("missing end marker"))?;
            let page_start = number(&d["start"])?;
            let page_end = number(&d["end"])?;
            if start < previous_end
                || end < start
                || tid != end_tid
                || page_end < page_start
                || (end - start) as f64 / 1000. > page_end - page_start + 1.
            {
                return Err(fail("unordered/inconsistent draw bounds"));
            }
            previous_end = end;
            let range = array(&d["range"])?;
            if range.len() != 2
                || unsigned(&range[0])? > unsigned(&range[1])?
                || unsigned(&range[1])? > unsigned(&d["rows"])?
                || unsigned(&range[1])? - unsigned(&range[0])? > 44
            {
                return Err(fail("invalid full-result/mounted range"));
            }
            let mut table_reads = 0;
            for read in array(&d["reads"])? {
                let a = number(&read["start"])?;
                let b = number(&read["end"])?;
                if a < page_start || b < a || b > page_end {
                    return Err(fail("geometry read outside draw"));
                }
                if read["tag"] == "TABLE" {
                    table_reads += 1;
                } else if read["tag"] != "TBODY" || read["id"] != "rows" {
                    return Err(fail("unexpected draw geometry target"));
                }
            }
            spans.push(Span { start, end, tid });
            rows.push(json!({"id":id,"phase":d["phase"],"native_start":start,"native_end":end,"native_tid":tid,"geometry_reads":array(&d["reads"])?.len(),"updating":table_reads>0,"contained_layouts":0,"partial_layouts":0}));
        }
        let mut outside = 0;
        for layout in &self.layouts {
            let contained = spans
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    s.tid == layout.tid && s.start <= layout.start && layout.end <= s.end
                })
                .map(|(i, _)| i)
                .collect::<Vec<_>>();
            if contained.len() > 1 {
                return Err(fail("ambiguous layout containment"));
            }
            if let Some(&i) = contained.first() {
                let count = unsigned(&rows[i]["contained_layouts"])?;
                rows[i]["contained_layouts"] = json!(count + 1);
            } else {
                let mut overlap = false;
                for (i, _) in spans.iter().enumerate().filter(|(_, s)| {
                    s.tid == layout.tid && s.start < layout.end && layout.start < s.end
                }) {
                    let count = unsigned(&rows[i]["partial_layouts"])?;
                    rows[i]["partial_layouts"] = json!(count + 1);
                    overlap = true;
                }
                if !overlap {
                    outside += 1;
                }
            }
        }
        let updating = rows.iter().filter(|r| r["updating"] == true).count();
        let forced = rows
            .iter()
            .filter(|r| r["updating"] == true && r["contained_layouts"].as_u64().unwrap_or(0) > 0)
            .count();
        let warm = rows
            .iter()
            .filter(|r| r["phase"] == "warm_query" && r["updating"] == true)
            .count();
        if updating < 97 || warm != 20 {
            return Err(fail("missing updating query/package coverage"));
        }
        let first8 = array(&report["packages"])?
            .iter()
            .take(8)
            .map(|p| format!("package_{}", p["id"].as_str().unwrap_or("")))
            .collect::<Vec<_>>();
        let first8_forced = rows.iter().any(|r| {
            first8.iter().any(|p| r["phase"] == *p)
                && r["contained_layouts"].as_u64().unwrap_or(0) > 0
        });
        let warm_forced = rows.iter().any(|r| {
            r["phase"] == "warm_query" && r["contained_layouts"].as_u64().unwrap_or(0) > 0
        });
        for p in array(&report["packages"])? {
            let phase = format!("package_{}", p["id"].as_str().unwrap_or(""));
            if !rows
                .iter()
                .any(|r| r["phase"] == phase && r["updating"] == true)
            {
                return Err(fail("missing package draw"));
            }
        }
        let mut checkpoint_metrics = Vec::new();
        let mut prior = BTreeMap::new();
        let mut previous_count = 0;
        for s in array(&report["snapshots"])? {
            if s["viewport"].is_null() {
                continue;
            }
            let count = unsigned(&s["viewport"]["draw_count"])?;
            if count < previous_count
                || count > draws.len() as u64
                || s["viewport"]["overflow"] != false
            {
                return Err(fail("checkpoint draw count drift"));
            }
            previous_count = count;
            let metrics = array(&s["layout_metrics"]["metrics"])?;
            let mut current = BTreeMap::new();
            for name in [
                "LayoutCount",
                "RecalcStyleCount",
                "LayoutDuration",
                "RecalcStyleDuration",
            ] {
                let found = metrics
                    .iter()
                    .filter(|v| v["name"] == name)
                    .collect::<Vec<_>>();
                if found.len() != 1 {
                    return Err(fail("missing/ambiguous browser layout metric"));
                }
                let n = number(&found[0]["value"])?;
                if prior.get(name).is_some_and(|old| n < *old) {
                    return Err(fail("decreasing cumulative metric"));
                }
                current.insert(name, n);
            }
            prior = current.clone();
            checkpoint_metrics
                .push(json!({"phase":s["phase"],"draw_count":count,"metrics":current}));
        }
        if previous_count != draws.len() as u64 || checkpoint_metrics.len() != 9 {
            return Err(fail("incomplete checkpoint metrics"));
        }
        Ok(
            json!({"draws":rows,"updating_draws":updating,"updating_draws_with_contained_layout":forced,"all_page_native_layouts":self.layouts.len(),"page_layouts_outside_draws":outside,"first8_has_contained_layout":first8_forced,"warm_queries_have_contained_layout":warm_forced,"checkpoint_metrics":checkpoint_metrics,"synchronous_draw_lead":forced*2>=updating&&first8_forced&&warm_forced}),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn e(v: Value) -> Event {
        serde_json::from_value(v).unwrap()
    }
    #[test]
    fn marker_and_layout_formats_are_strict() {
        let mut t = Timeline::new(1);
        let mark = json!({"pid":1,"tid":2,"ts":10,"name":"miser_viewport_draw_1_begin","cat":"blink.user_timing"});
        t.observe(&e(mark.clone())).unwrap();
        assert!(t.observe(&e(mark)).is_err());
        assert!(
            t.observe(&e(json!({"pid":1,"name":"Layout","ph":"B"})))
                .is_err()
        );
        assert!(
            t.observe(&e(
                json!({"pid":1,"name":"Layout","ph":"X","ts":u64::MAX,"dur":1})
            ))
            .is_err()
        );
        t.observe(&e(json!({"pid":99,"name":"Layout","ph":"B"})))
            .unwrap();
    }
}
