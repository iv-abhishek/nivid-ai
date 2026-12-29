//! TASK-016, step 2: SQLCipher builds on each system, and nothing readable reaches the disk.
use rusqlite::Connection;
use std::path::Path;

fn holds(dir: &Path, word: &[u8]) -> Vec<String> {
    let files = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path());
    files.filter(|f| std::fs::read(f).unwrap().windows(word.len()).any(|w| w == word)).map(|f| f.display().to_string()).collect()
}

#[test]
fn the_storage_library_encrypts_the_file_and_the_files_beside_it() {
    for mode in ["wal", "delete"] {
        let dir = std::env::temp_dir().join(format!("nivid-store-trial-{mode}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.db");
        let open = |key: &str| {
            let c = Connection::open(&file).unwrap();
            c.execute_batch(&format!("PRAGMA key = \"x'{key}'\";")).unwrap();
            c
        };
        let key = "ab".repeat(32);
        let c = open(&key);
        let version: String = c.query_row("PRAGMA cipher_version", [], |r| r.get(0)).unwrap();
        assert!(!version.is_empty());
        c.query_row(&format!("PRAGMA journal_mode = {mode}"), [], |_| Ok(())).unwrap();
        c.execute_batch("CREATE TABLE t (x TEXT);").unwrap();
        // Half done, so that the files beside it are there.
        c.execute_batch("BEGIN; INSERT INTO t VALUES ('Secret laboratory of the town'); ").unwrap();
        let many = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000) INSERT INTO t SELECT 'Secret laboratory of the town ' || i FROM n;";
        c.execute_batch(&format!("PRAGMA cache_size = 10; {many}")).unwrap();
        let beside = std::fs::read_dir(&dir).unwrap().count();
        assert!(beside > 1, "{mode}: no file beside it to look at");
        assert!(holds(&dir, b"Secret laboratory").is_empty(), "{mode}: {:?}", holds(&dir, b"Secret laboratory"));
        c.execute_batch("COMMIT;").unwrap();
        drop(c);
        assert!(holds(&dir, b"Secret laboratory").is_empty() && holds(&dir, b"SQLite format").is_empty());
        let count = |c: Connection| c.query_row("SELECT count(*) FROM t", [], |r| r.get::<_, i64>(0));
        assert_eq!(count(open(&key)).unwrap(), 20001);
        assert!(count(open(&"cd".repeat(32))).is_err());
        assert!(count(Connection::open(&file).unwrap()).is_err(), "no key at all");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
