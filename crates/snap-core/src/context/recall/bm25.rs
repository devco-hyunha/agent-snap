//! 표준 BM25(`k1=1.2`, `b=0.75`) 점수 계산.

use std::collections::HashMap;
use std::collections::HashSet;

use crate::consts::context::BM25_B;
use crate::consts::context::BM25_K1;
use crate::context::journal::JournalRow;
use crate::context::recall::tokenize::tokenize;
use crate::context::recall::types::TokenizedDoc;

/// 저널 행 목록에 대한 쿼리 BM25 점수 계산.
#[must_use]
pub fn score_bm25<'a>(rows: &'a [JournalRow], query: &str) -> Vec<(TokenizedDoc<'a>, f64)> {
    let query_terms: Vec<String> = tokenize(query);
    if rows.is_empty() || query_terms.is_empty() {
        return Vec::new();
    }
    let docs: Vec<TokenizedDoc<'a>> = rows.iter().map(doc_of).collect();
    let n = docs.len() as f64;
    let avg_len = (docs.iter().map(|d| d.len).sum::<usize>() as f64 / n).max(1.0);
    let mut df: HashMap<String, usize> = HashMap::new();
    for doc in &docs {
        for term in &doc.unique {
            *df.entry(term.clone()).or_insert(0) += 1;
        }
    }
    docs.into_iter()
        .map(|doc| {
            let mut score = 0.0;
            let doc_len = doc.len as f64;
            for term in &query_terms {
                let tf = *doc.tf.get(term).unwrap_or(&0) as f64;
                if tf == 0.0 {
                    continue;
                }
                let doc_freq = *df.get(term.as_str()).unwrap_or(&0) as f64;
                let idf = ((n - doc_freq + 0.5) / (doc_freq + 0.5) + 1.0).ln() + 1.0;
                let denom = tf + BM25_K1 * (1.0 - BM25_B + BM25_B * doc_len / avg_len);
                score += idf * (tf * (BM25_K1 + 1.0)) / denom;
            }
            (doc, score)
        })
        .collect()
}

/// 저널 행 하나를 토큰화 문서로 변환.
fn doc_of(row: &JournalRow) -> TokenizedDoc<'_> {
    let mut combined = row.body.clone();
    if let Some(key) = &row.key {
        combined.push(' ');
        combined.push_str(key);
    }
    let tokens = tokenize(&combined);
    let len = tokens.len();
    let mut tf = HashMap::new();
    let mut unique = HashSet::new();
    for token in tokens {
        *tf.entry(token.clone()).or_insert(0) += 1;
        unique.insert(token);
    }
    TokenizedDoc {
        row,
        tf,
        unique,
        len,
    }
}
