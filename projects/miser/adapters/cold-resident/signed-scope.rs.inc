
// Safe measurement extension only; original GlobalAlloc forwarding is unchanged.
impl Scope {
    pub fn finish_signed(self) -> (i128, u64, u64, u64) {
        (
            i128::from(LIVE.load(Relaxed)) - i128::from(self.live),
            PEAK.load(Relaxed) - self.live,
            CALLS.load(Relaxed) - self.calls,
            REQUESTED.load(Relaxed) - self.requested,
        )
    }
}
