
    #[cfg(feature = "cold-residents")]
    #[test]
    fn failed_cold_rebuild_preserves_active_export_query_and_lru() {
        let mut engine = BrowserEngine::new();
        let first = load(&mut engine, &season_package(20222023)).unwrap();
        let second = load(&mut engine, &season_package(20232024)).unwrap();
        load(&mut engine, &season_package(20242025)).unwrap();
        let before_order = engine.resident_revisions();
        let before_query = serde_json::to_value(engine.execute(&request("")).unwrap()).unwrap();
        let before_export = engine.export_package().unwrap();
        let before_metadata = engine.package_metadata().unwrap();
        // Deliberate private fixture corruption, not a production mutation path.
        let old_source = std::mem::take(&mut engine.resident[1].package.source);
        assert!(engine.select_revision(&second).is_err());
        assert_eq!(engine.resident_revisions(), before_order);
        assert_eq!(engine.export_package().unwrap(), before_export);
        assert_eq!(engine.package_metadata().unwrap(), before_metadata);
        assert_eq!(serde_json::to_value(engine.execute(&request("")).unwrap()).unwrap(), before_query);
        engine.resident[1].package.source = old_source;
        engine.select_revision(&second).unwrap();
        engine.select_revision(&first).unwrap();
        assert_eq!(engine.execute(&request("")).unwrap().season, 20222023);
    }
    #[cfg(feature = "cold-residents")]
    #[test]
    fn noncanonical_revision_and_complete_values_survive_repeated_cold_promotions() {
        let mut engine = BrowserEngine::new();
        let bytes = serde_json::to_vec_pretty(&season_package(20232024)).unwrap();
        let revision = engine.load_bytes(&bytes).unwrap();
        assert_eq!(revision, format!("{:x}", Sha256::digest(&bytes)));
        let expected_export = engine.export_package().unwrap();
        let expected_metadata = engine.package_metadata().unwrap();
        let expected_query = serde_json::to_value(engine.execute(&request("")).unwrap()).unwrap();
        let expected_detail = engine.player_detail(1).unwrap();
        let second = load(&mut engine, &season_package(20242025)).unwrap();
        for _ in 0..4 {
            assert_eq!(engine.load_bytes(&bytes).unwrap(), revision);
            assert_eq!(engine.export_package().unwrap(), expected_export);
            assert_eq!(engine.package_metadata().unwrap(), expected_metadata);
            assert_eq!(engine.player_detail(1).unwrap(), expected_detail);
            assert_eq!(serde_json::to_value(engine.execute(&request("")).unwrap()).unwrap(), expected_query);
            assert_eq!(serde_json::from_str::<Vec<String>>(&engine.resident_revisions()).unwrap().len(), 2);
            engine.select_revision(&second).unwrap();
        }
    }
    #[cfg(feature = "cold-residents")]
    #[test]
    fn failed_cold_rebuild_with_no_active_keeps_unloaded_state_and_residents() {
        let mut engine = BrowserEngine::new();
        let first = load(&mut engine, &season_package(20232024)).unwrap();
        load(&mut engine, &season_package(20242025)).unwrap();
        engine.unload_active();
        let before_order = engine.resident_revisions();
        let previous_schema = engine.resident[0].package.schema_version;
        engine.resident[0].package.schema_version = 2;
        assert!(engine.select_revision(&first).is_err());
        assert!(engine.active.is_none());
        assert_eq!(engine.resident_revisions(), before_order);
        assert!(engine.execute(&request("")).is_err());
        engine.resident[0].package.schema_version = previous_schema;
        engine.select_revision(&first).unwrap();
        assert_eq!(engine.execute(&request("")).unwrap().season, 20232024);
    }
