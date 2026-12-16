//! 언어 혼합 스캔. 대상 언어 밖 문자 구간을 순수 함수로 찾는다.

use crate::monitor::language_mixed::marks::prose_span;
use crate::monitor::language_mixed::types::MixedSpan;

/// 본문 안에서 대상 언어 밖 문자 구간을 찾는다. 구간 위치는 원문 문자 위치.
#[must_use]
pub fn scan_mixed_spans(text: &str) -> Vec<MixedSpan> {
    let chars: Vec<char> = text.chars().collect();
    let mut spans = Vec::new();
    for (start, end) in prose_span(text) {
        let mut run_start: Option<usize> = None;
        let mut run_text = String::new();
        let mut char_pos = start;
        for ch in chars[start..end].iter().copied() {
            if is_outside_script(ch) {
                run_start.get_or_insert(char_pos);
                run_text.push(ch);
            } else {
                flush_run(&mut spans, &mut run_start, &mut run_text, char_pos);
            }
            char_pos += 1;
        }
        flush_run(&mut spans, &mut run_start, &mut run_text, char_pos);
    }
    spans
}

/// 대상 언어 밖 문자인지 확인. 한자·가나 문면만 밖으로 본다.
fn is_outside_script(ch: char) -> bool {
    is_hanzi(ch) || is_kana(ch)
}

/// 한자 문면인지 확인. 기본 문면과 호환 문면을 함께 본다.
fn is_hanzi(ch: char) -> bool {
    matches!(ch,
        '\u{4E00}'..='\u{9FFF}'
        | '\u{3400}'..='\u{4DBF}'
        | '\u{F900}'..='\u{FAFF}'
    )
}

/// 가나 문면인지 확인. 히라가나·가타카나와 반가음 조합을 함께 본다.
fn is_kana(ch: char) -> bool {
    matches!(ch,
        '\u{3041}'..='\u{3096}'
        | '\u{30A1}'..='\u{30FA}'
        | '\u{3099}'
        | '\u{309A}'
    )
}

/// 이어진 밖 문자 구간을 목록에 넣고 모은 값을 되돌린다.
fn flush_run(
    spans: &mut Vec<MixedSpan>,
    run_start: &mut Option<usize>,
    run_text: &mut String,
    char_pos: usize,
) {
    if let Some(start) = run_start.take() {
        spans.push(MixedSpan {
            start,
            end: char_pos,
            text: std::mem::take(run_text),
        });
    }
}
