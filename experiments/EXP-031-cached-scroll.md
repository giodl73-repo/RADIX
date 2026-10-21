# EXP031: cached scroll component rejection screen

Question: does reusing the pre-write scrollY in render reduce total native Layout,
or merely move it into the immediately nested draw? EXP030 qualifies the operation,
not the getter. Compare original/candidate/candidate/original in four fresh owned
Chromium processes, using original retained EXP026 HTML/CSS and table modules.
Disable application bootstrap; synthetic 1000-player rows and scripted actions
are a component fixture, not a full workload or production artifact build.

Only candidate source edit: read body rect then scrollY in the original order,
reuse that scrollY in the later condition. Serve that exact replacement in memory;
record served hashes and preserve all other application files. No consumer edits.

Capture complete native Layout events under render and nested draw marks, plus
Performance metric deltas and semantic snapshots. Compare full render totals,
including nested work. Qualification requires >=25% fewer full-render Layout
events in BOTH opposite-order pairs, with equal operation count and identical
semantic snapshots. Native boundaries must be complete, same-thread and nested;
partial Layout overlaps fail rather than silently disappear. Report outside work.
Reject on failure; do not spend full-workload captures on a failed component lead.

Exercise initial/repeated/reversed/filtered/empty/goalie render, scrolled requery,
focus/recycling, keyboard boundary navigation, all-row mode, resize and simulated
print events. Synthetic snapshots cannot establish full accessibility, actual PDF,
export, compositor scrolling or end-to-end parity. A passing screen only permits
a separately staged production-contract trial with those checks and repeated
normal whole-browser measurements. No memory/latency/adoption acceptance here.
Keep 250MiB/500ms gates and Android/private hosted CI deferrals unchanged.
