use std::collections::HashMap;

use crate::agent::text_utils::tokenize;
use crate::web::db::VectorEntryRow;

#[derive(Debug, Clone, serde::Serialize)]
pub struct SearchResult {
    pub entry_id: i64,
    pub content: String,
    pub metadata_json: String,
    pub score: f64,
}

pub fn build_vocabulary(docs: &[&str]) -> Vec<String> {
    let mut vocab_set: std::collections::HashSet<String> = std::collections::HashSet::new();
    for doc in docs {
        for token in tokenize(doc) {
            vocab_set.insert(token);
        }
    }
    let mut vocab: Vec<String> = vocab_set.into_iter().collect();
    vocab.sort();
    vocab
}

pub fn compute_doc_frequencies(docs: &[&str]) -> HashMap<String, f64> {
    document_frequencies(docs.iter().copied())
}

fn document_frequencies<'a>(docs: impl Iterator<Item = &'a str>) -> HashMap<String, f64> {
    let mut df: HashMap<String, f64> = HashMap::new();
    for doc in docs {
        let unique: std::collections::HashSet<String> = tokenize(doc).into_iter().collect();
        for term in unique {
            *df.entry(term).or_insert(0.0) += 1.0;
        }
    }
    df
}

pub fn tfidf_vector(
    text: &str,
    vocab: &[String],
    df: &HashMap<String, f64>,
    total_docs: f64,
) -> Vec<f64> {
    let tokens = tokenize(text);
    let total_terms = tokens.len() as f64;
    if total_terms == 0.0 {
        return vec![0.0; vocab.len()];
    }

    let mut tf: HashMap<String, f64> = HashMap::new();
    for token in &tokens {
        *tf.entry(token.clone()).or_insert(0.0) += 1.0;
    }

    vocab
        .iter()
        .map(|term| {
            let term_freq = tf.get(term).copied().unwrap_or(0.0) / total_terms;
            let doc_freq = df.get(term).copied().unwrap_or(0.0);
            let idf = if doc_freq > 0.0 {
                (total_docs / doc_freq).ln() + 1.0
            } else {
                1.0
            };
            term_freq * idf
        })
        .collect()
}

pub fn cosine_similarity(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let dot: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let mag_a: f64 = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    let mag_b: f64 = b.iter().map(|x| x * x).sum::<f64>().sqrt();
    if mag_a == 0.0 || mag_b == 0.0 {
        return 0.0;
    }
    dot / (mag_a * mag_b)
}

pub fn similarity_search(
    query: &str,
    entries: &[VectorEntryRow],
    top_k: usize,
) -> Vec<SearchResult> {
    if entries.is_empty() {
        return Vec::new();
    }
    let documents: Vec<SparseTerms> = entries
        .iter()
        .map(|entry| SparseTerms::new(&entry.content))
        .collect();
    let mut frequencies: HashMap<&str, f64> = HashMap::new();
    for document in &documents {
        for term in document.counts.keys() {
            *frequencies.entry(term.as_str()).or_insert(0.0) += 1.0;
        }
    }
    let total_docs = documents.len() as f64;
    let query = SparseTerms::new(query);
    let query_weights = query.weights(&frequencies, total_docs);
    let query_magnitude = SparseTerms::magnitude(&query_weights);
    let mut scored: Vec<(usize, f64)> = documents
        .iter()
        .enumerate()
        .filter_map(|(position, document)| {
            let weights = document.weights(&frequencies, total_docs);
            let magnitude = SparseTerms::magnitude(&weights);
            if query_magnitude == 0.0 || magnitude == 0.0 {
                return None;
            }
            let score = SparseTerms::dot(&query_weights, &weights) / (query_magnitude * magnitude);
            (score > 0.0).then_some((position, score))
        })
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    scored.truncate(top_k);
    scored
        .into_iter()
        .map(|(position, score)| {
            let entry = &entries[position];
            SearchResult {
                entry_id: entry.id,
                content: entry.content.clone(),
                metadata_json: entry.metadata_json.clone(),
                score,
            }
        })
        .collect()
}

struct SparseTerms {
    counts: std::collections::BTreeMap<String, f64>,
    total: f64,
}

impl SparseTerms {
    fn new(text: &str) -> Self {
        let tokens = tokenize(text);
        let total = tokens.len() as f64;
        let mut counts = std::collections::BTreeMap::new();
        for token in tokens {
            *counts.entry(token).or_insert(0.0) += 1.0;
        }
        Self { counts, total }
    }

    fn weights(&self, frequencies: &HashMap<&str, f64>, total_docs: f64) -> Vec<(&str, f64)> {
        self.counts
            .iter()
            .filter_map(|(term, count)| {
                let doc_freq = *frequencies.get(term.as_str())?;
                let idf = (total_docs / doc_freq).ln() + 1.0;
                Some((term.as_str(), count / self.total * idf))
            })
            .collect()
    }

    fn magnitude(weights: &[(&str, f64)]) -> f64 {
        weights
            .iter()
            .fold(0.0, |sum, (_, weight)| sum + weight * weight)
            .sqrt()
    }

    fn dot(left: &[(&str, f64)], right: &[(&str, f64)]) -> f64 {
        let mut right = right.iter().peekable();
        let mut sum = 0.0;
        for (term, weight) in left {
            while right.next_if(|(other, _)| other < term).is_some() {}
            if let Some((_, other)) = right.next_if(|(other, _)| other == term) {
                sum += weight * other;
            }
        }
        sum
    }
}

pub fn compute_embedding_for_storage(content: &str, existing_entries: &[VectorEntryRow]) -> String {
    let mut frequencies =
        document_frequencies(existing_entries.iter().map(|entry| entry.content.as_str()));
    let terms = SparseTerms::new(content);
    for term in terms.counts.keys() {
        *frequencies.entry(term.clone()).or_default() += 1.0;
    }
    let mut vocabulary: Vec<_> = frequencies.into_iter().collect();
    vocabulary.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let total_docs = (existing_entries.len() + 1) as f64;
    let vector: Vec<_> = vocabulary
        .into_iter()
        .map(|(term, frequency)| match terms.counts.get(&term) {
            Some(count) => (count / terms.total) * ((total_docs / frequency).ln() + 1.0),
            None => 0.0,
        })
        .collect();
    serde_json::to_string(&vector).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dense_reference(query: &str, entries: &[VectorEntryRow], top_k: usize) -> Vec<SearchResult> {
        if entries.is_empty() {
            return Vec::new();
        }
        let docs: Vec<&str> = entries.iter().map(|e| e.content.as_str()).collect();
        let vocab = build_vocabulary(&docs);
        let df = compute_doc_frequencies(&docs);
        let total_docs = docs.len() as f64;
        let query_vec = tfidf_vector(query, &vocab, &df, total_docs);
        let mut scored: Vec<SearchResult> = entries
            .iter()
            .map(|entry| SearchResult {
                entry_id: entry.id,
                content: entry.content.clone(),
                metadata_json: entry.metadata_json.clone(),
                score: cosine_similarity(
                    &query_vec,
                    &tfidf_vector(&entry.content, &vocab, &df, total_docs),
                ),
            })
            .collect();
        scored.sort_by(|a, b| b.score.total_cmp(&a.score));
        scored.truncate(top_k);
        scored.into_iter().filter(|r| r.score > 0.0).collect()
    }

    fn signature(results: &[SearchResult]) -> Vec<(i64, u64, String, String)> {
        results
            .iter()
            .map(|r| {
                (
                    r.entry_id,
                    r.score.to_bits(),
                    r.content.clone(),
                    r.metadata_json.clone(),
                )
            })
            .collect()
    }

    #[test]
    fn sparse_search_matches_the_dense_reference_bit_for_bit() {
        let words = [
            "rust",
            "speicher",
            "Größe",
            "straße",
            "index",
            "the",
            "suche",
            "café",
            "中文",
            "data",
            "memory",
            "ai",
            "x",
            "Rust",
            "SUCHE",
            "--",
            "!!",
            "ünïcode",
        ];
        let mut seed = 0x51ed_0006u64;
        let mut next = move || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize
        };
        let sizes: &[usize] = if cfg!(miri) {
            &[0, 1, 3]
        } else {
            &[0, 1, 2, 7, 40, 160]
        };
        for &size in sizes {
            let entries: Vec<VectorEntryRow> = (0..size)
                .map(|n| {
                    let length = next() % 12;
                    let content = (0..length)
                        .map(|_| words[next() % words.len()])
                        .collect::<Vec<_>>()
                        .join(" ");
                    let content = if n % 9 == 4 && n > 0 {
                        "rust speicher".to_owned()
                    } else {
                        content
                    };
                    VectorEntryRow {
                        id: (size as i64 * 3) - n as i64,
                        collection_id: 1,
                        content,
                        metadata_json: format!("{{\"n\":{n}}}"),
                        embedding_json: "[]".to_owned(),
                        created_at: String::new(),
                    }
                })
                .collect();
            let queries = [
                "",
                "!!",
                "rust",
                "rust speicher",
                "RUST rust unknownword",
                "größe straße café 中文",
                "unknownword",
                "x ai x",
            ];
            for query in queries {
                for top_k in [0, 1, 3, 5, usize::MAX] {
                    assert_eq!(
                        signature(&similarity_search(query, &entries, top_k)),
                        signature(&dense_reference(query, &entries, top_k)),
                        "{size} {query:?} {top_k}"
                    );
                }
            }
        }
    }
}
