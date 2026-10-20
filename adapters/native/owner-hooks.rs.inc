// MISER EXP023 destructive diagnostics in an isolated source copy only.
impl BrowserEngine {
    pub fn miser_release_repositories(&mut self, inactive: bool) {
        if inactive {
            for window in &mut self.resident { window.repository.miser_release_owning_heap(); }
        } else if let Some(window) = &mut self.active {
            window.repository.miser_release_owning_heap();
        }
    }
    pub fn miser_envelope_bytes(&self) -> (usize, usize) {
        let cells = self.resident.capacity() * std::mem::size_of::<ActivePackage>();
        let revisions = self.resident.iter().chain(self.active.iter()).map(|w| w.revision.capacity()).sum();
        (cells, revisions)
    }
    pub fn miser_release_sources(&mut self, inactive: bool) {
        fn clear(package: &mut SeasonPackage) {
            drop(std::mem::take(&mut package.source));
            package.observed_at = None; package.fetched_at = None;
            drop(std::mem::take(&mut package.bios));
            drop(std::mem::take(&mut package.stats));
            drop(std::mem::take(&mut package.goalies));
        }
        if inactive { for window in &mut self.resident { clear(&mut window.package); } }
        else if let Some(window) = &mut self.active { clear(&mut window.package); }
    }
}
