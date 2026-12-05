use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::web::db::Database;

pub struct VectorDB;

impl VectorDB {
    fn tokenize(text: &str) -> Vec<String> {
        crate::text::tokenize(text)
    }

    fn compute_tf(terms: &[String]) -> BTreeMap<String, f64> {
        let mut tf = BTreeMap::new();
        let total = terms.len() as f64;
        for term in terms {
            *tf.entry(term.clone()).or_insert(0.0) += 1.0;
        }
        for val in tf.values_mut() {
            *val /= total;
        }
        tf
    }

    pub fn rebuild_all(db: &Arc<Database>) -> Result<(usize, usize), String> {
        let all_data = db.get_approved_data()?;
        if all_data.is_empty() {
            db.replace_all_vectors(std::iter::empty())?;
            return Ok((0, 0));
        }

        let total_docs = all_data.len() as f64;
        let mut doc_freq: HashMap<String, f64> = HashMap::new();

        let mut doc_terms: Vec<Vec<String>> = Vec::new();
        for item in &all_data {
            let combined = format!("{} {}", item.input, item.output);
            let terms = Self::tokenize(&combined);
            let unique: std::collections::HashSet<&String> = terms.iter().collect();
            for term in unique {
                *doc_freq.entry(term.clone()).or_insert(0.0) += 1.0;
            }
            doc_terms.push(terms);
        }

        for df in doc_freq.values_mut() {
            *df = (total_docs / *df).ln() + 1.0;
        }

        let idf = &doc_freq;
        let rows: Vec<(i64, String, f64)> = all_data
            .iter()
            .zip(&doc_terms)
            .flat_map(|(item, terms)| {
                Self::compute_tf(terms)
                    .into_iter()
                    .filter_map(move |(term, tf_val)| {
                        idf.get(&term)
                            .map(|idf_val| (item.id, term, tf_val * idf_val))
                    })
            })
            .collect();
        let total_vectors = db.replace_all_vectors(rows)?;

        Ok((all_data.len(), total_vectors))
    }

    pub fn search(
        db: &Arc<Database>,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let terms = Self::tokenize(query);
        if terms.is_empty() {
            return Ok(Vec::new());
        }

        let matches = db.search_vectors(&terms, top_k)?;

        db.ranked_sources(&matches)
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SearchResult {
    pub source_id: i64,
    pub input: String,
    pub output: String,
    pub score: f64,
    pub source_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    type Rows = Vec<(i64, String, u64)>;

    fn database(directory: &tempfile::TempDir, name: &str) -> Arc<Database> {
        let path = directory.path().join(name);
        let db = Arc::new(Database::open(path.to_str().unwrap()).unwrap());
        let items = [
            ("What is ownership?", "Each value has one owner."),
            (
                "What is borrowing?",
                "A reference lends a value without owning it.",
            ),
            ("Größe und Straße", "Unicode words straße größe"),
            ("", "only an answer"),
            ("rust rust rust", "rust"),
            (
                "Lifetimes",
                "Lifetimes tie references to scopes; ownership ends at scope end.",
            ),
        ];
        for (input, output) in items {
            db.insert_approved_data(None, input, output, 1.0, None)
                .unwrap();
        }
        db
    }

    fn stored(db: &Database) -> (Rows, i64, i64) {
        let conn = db.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT source_id, term, tfidf_score FROM vectors")
            .unwrap();
        let mut rows: Rows = stmt
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get::<_, f64>(2)?.to_bits()))
            })
            .unwrap()
            .map(|row| row.unwrap())
            .collect();
        rows.sort();
        let (count, max): (i64, i64) = conn
            .query_row(
                "SELECT COUNT(*), COALESCE(MAX(id), 0) FROM vectors",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        (rows, count, max)
    }

    fn rebuild_row_by_row(db: &Arc<Database>) -> (usize, usize) {
        db.clear_all_vectors().unwrap();
        let all_data = db.get_approved_data().unwrap();
        let total_docs = all_data.len() as f64;
        let mut doc_freq: HashMap<String, f64> = HashMap::new();
        let mut doc_terms: Vec<Vec<String>> = Vec::new();
        for item in &all_data {
            let terms = VectorDB::tokenize(&format!("{} {}", item.input, item.output));
            let unique: std::collections::HashSet<&String> = terms.iter().collect();
            for term in unique {
                *doc_freq.entry(term.clone()).or_insert(0.0) += 1.0;
            }
            doc_terms.push(terms);
        }
        let mut total_vectors = 0;
        for (i, item) in all_data.iter().enumerate() {
            for (term, tf_val) in &VectorDB::compute_tf(&doc_terms[i]) {
                let idf_val = (total_docs / doc_freq[term]).ln() + 1.0;
                db.insert_vector(item.id, term, tf_val * idf_val).unwrap();
                total_vectors += 1;
            }
        }
        (all_data.len(), total_vectors)
    }

    #[test]
    fn rebuilt_scores_and_rank_order_match_for_repeated_and_unique_terms() {
        for docs in [
            ["alpha alpha alpha", "alpha beta", "beta beta gamma"],
            ["alpha delta", "beta epsilon", "gamma zeta"],
        ] {
            let open = || Arc::new(Database::open(":memory:").unwrap());
            let reference = open();
            let candidate = open();
            for db in [&reference, &candidate] {
                for input in docs {
                    db.insert_approved_data(None, input, "", 1.0, None).unwrap();
                }
            }
            assert_eq!(
                VectorDB::rebuild_all(&candidate).unwrap(),
                rebuild_row_by_row(&reference)
            );
            assert_eq!(stored(&candidate), stored(&reference));
            for query in ["alpha", "gamma alpha", "delta beta", "absent"] {
                let hits = |db| {
                    VectorDB::search(db, query, 10)
                        .unwrap()
                        .into_iter()
                        .map(|hit| {
                            (
                                hit.source_id,
                                hit.input,
                                hit.output,
                                hit.source_url,
                                hit.score.to_bits(),
                            )
                        })
                        .collect::<Vec<_>>()
                };
                assert_eq!(hits(&candidate), hits(&reference));
            }
        }
    }

    #[test]
    fn one_transaction_stores_the_rows_of_the_row_by_row_rebuild() {
        let directory = tempfile::tempdir().unwrap();
        let reference = database(&directory, "reference.db");
        let candidate = database(&directory, "candidate.db");
        for _ in 0..2 {
            assert_eq!(
                VectorDB::rebuild_all(&candidate).unwrap(),
                rebuild_row_by_row(&reference)
            );
            let (rows, count, max) = stored(&candidate);
            assert!(count > 20);
            assert_eq!((rows, count, max), stored(&reference));
        }
    }

    #[test]
    fn rebuilds_store_the_same_rows_under_the_same_ids() {
        let directory = tempfile::tempdir().unwrap();
        let in_id_order = |db: &Database| {
            let conn = db.conn.lock().unwrap();
            let mut stmt = conn
                .prepare("SELECT id, source_id, term, tfidf_score FROM vectors ORDER BY id")
                .unwrap();
            stmt.query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, f64>(3)?.to_bits(),
                ))
            })
            .unwrap()
            .map(|row| row.unwrap())
            .collect::<Vec<_>>()
        };
        let first = database(&directory, "first.db");
        let second = database(&directory, "second.db");
        VectorDB::rebuild_all(&first).unwrap();
        VectorDB::rebuild_all(&second).unwrap();
        let rows = in_id_order(&first);
        assert!(rows.len() > 20);
        assert_eq!(rows, in_id_order(&second));
        for pair in rows.windows(2) {
            if pair[0].1 == pair[1].1 {
                assert!(pair[0].2 < pair[1].2, "{pair:?}");
            }
        }
        VectorDB::rebuild_all(&second).unwrap();
        let again = in_id_order(&second);
        assert_eq!(
            again.iter().map(|r| (r.1, &r.2, r.3)).collect::<Vec<_>>(),
            rows.iter().map(|r| (r.1, &r.2, r.3)).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_failed_rebuild_keeps_the_previous_vectors() {
        let directory = tempfile::tempdir().unwrap();
        let db = database(&directory, "airust.db");
        VectorDB::rebuild_all(&db).unwrap();
        let before = stored(&db);
        db.insert_approved_data(None, "a new question", "an answer about failing", 1.0, None)
            .unwrap();
        db.conn
            .lock()
            .unwrap()
            .execute_batch(
                "CREATE TEMP TRIGGER refuse_vector BEFORE INSERT ON vectors WHEN NEW.term = 'failing' \
                 BEGIN SELECT RAISE(ABORT, 'refused'); END;",
            )
            .unwrap();
        assert!(VectorDB::rebuild_all(&db).is_err());
        assert_eq!(stored(&db), before);
        db.conn
            .lock()
            .unwrap()
            .execute_batch("DROP TRIGGER refuse_vector;")
            .unwrap();
        VectorDB::rebuild_all(&db).unwrap();
        assert!(stored(&db).1 > before.1);
    }
}

#[cfg(test)]
mod ranked_source_tests {
    use super::*;
    use rusqlite::params;

    type Hit = (i64, u64, String, String, Option<String>);

    fn original(db: &Database, k: usize) -> Result<Vec<Hit>, String> {
        let mut hits = Vec::new();
        for (id, score) in db.search_vectors(&["term".into()], k)? {
            if let Some(row) = db.get_approved_data_by_id(id)? {
                hits.push((id, score.to_bits(), row.input, row.output, row.source_url));
            }
        }
        Ok(hits)
    }

    #[test]
    fn ranked_hits_match_individual_reads_including_missing_and_invalid_sources() {
        let db = Arc::new(Database::open(":memory:").unwrap());
        {
            let mut conn = db.conn.lock().unwrap();
            conn.execute_batch("PRAGMA foreign_keys=OFF").unwrap();
            let tx = conn.transaction().unwrap();
            for id in 1..=520 {
                if id != 3 {
                    tx.execute(
                        "INSERT INTO approved_data(id,input,output,source_url) VALUES(?,?,?,?)",
                        params![
                            id,
                            format!("Frage {id}"),
                            format!("Grüße 東京 {id}"),
                            (id % 2 == 0).then(|| format!("https://example.test/{id}"))
                        ],
                    )
                    .unwrap();
                }
                let score = if id == 3 {
                    100.0
                } else {
                    (id % 11) as f64 + 0.1
                };
                tx.execute(
                    "INSERT INTO vectors(source_id,term,tfidf_score) VALUES(?,'term',?)",
                    params![id, score],
                )
                .unwrap();
            }
            tx.commit().unwrap();
        }
        let search = |k| {
            VectorDB::search(&db, "term", k).map(|hits| {
                hits.into_iter()
                    .map(|h| {
                        (
                            h.source_id,
                            h.score.to_bits(),
                            h.input,
                            h.output,
                            h.source_url,
                        )
                    })
                    .collect::<Vec<_>>()
            })
        };
        for k in [0, 1, 2, 5, 256, 257, 800] {
            assert_eq!(search(k), original(&db, k));
        }
        let hits = search(800).unwrap();
        let known = hits.iter().find(|hit| hit.0 == 42).unwrap();
        assert_eq!(
            known,
            &(
                42,
                9.1_f64.to_bits(),
                "Frage 42".to_owned(),
                "Grüße 東京 42".to_owned(),
                Some("https://example.test/42".to_owned()),
            )
        );
        assert!(search(1).unwrap().is_empty());
        let rank = db.search_vectors(&["term".into()], 5).unwrap();
        let conn = db.conn.lock().unwrap();
        conn.execute(
            "UPDATE approved_data SET weight=x'ff' WHERE id=?",
            [rank[1].0],
        )
        .unwrap();
        conn.execute(
            "UPDATE approved_data SET input=x'fe' WHERE id=?",
            [rank[2].0],
        )
        .unwrap();
        drop(conn);
        let err = original(&db, 5).unwrap_err();
        assert!(err.starts_with("Get approved data error:"));
        assert_eq!(search(5).unwrap_err(), err);
    }
}
