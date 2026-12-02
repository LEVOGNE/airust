use std::collections::HashMap;
use std::sync::Arc;

use crate::web::db::Database;

pub struct VectorDB;

impl VectorDB {
    fn tokenize(text: &str) -> Vec<String> {
        crate::text::tokenize(text)
    }

    fn compute_tf(terms: &[String]) -> HashMap<String, f64> {
        let mut tf = HashMap::new();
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

        let mut idf: HashMap<String, f64> = HashMap::new();
        for (term, df) in &doc_freq {
            idf.insert(term.clone(), (total_docs / df).ln() + 1.0);
        }

        let idf = &idf;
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

        let mut results = Vec::new();
        for (source_id, score) in matches {
            if let Some(data) = db.get_approved_data_by_id(source_id)? {
                results.push(SearchResult {
                    source_id,
                    input: data.input,
                    output: data.output,
                    score,
                    source_url: data.source_url,
                });
            }
        }

        Ok(results)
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
