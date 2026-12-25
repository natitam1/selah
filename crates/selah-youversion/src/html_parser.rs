//! Parses YouVersion Platform API v1 `format=html&include_headings=true` responses into
//! a structured [`ChapterDocument`] preserving section headings, cross-references, flowing
//! paragraphs, poetry indents, red-letter spans, and exact verse boundaries.

use crate::types::{ChapterBlock, ChapterDocument, VerseSpan};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlockKind {
    Heading,
    CrossRef,
    Paragraph,
    Poetry(u8),
}

/// Parses YouVersion HTML chapter markup into a structured [`ChapterDocument`].
#[must_use]
pub fn parse_youversion_html(
    book_usfm: &str,
    book_name: &str,
    chapter: u16,
    translation_abbrev: &str,
    copyright: &str,
    html: &str,
) -> ChapterDocument {
    let mut blocks: Vec<ChapterBlock> = Vec::new();
    let mut current_block: Option<BlockKind> = None;
    let mut current_text = String::new();
    let mut current_spans: Vec<VerseSpan> = Vec::new();
    let mut current_verse: u16 = 0;
    let mut verse_number_pending = false;
    let mut in_red_letter = false;
    let mut skip_depth: usize = 0;
    let mut in_verse_label = false;

    let flush_span = |spans: &mut Vec<VerseSpan>,
                      buf: &mut String,
                      verse: u16,
                      red_letter: bool,
                      show_number: &mut bool| {
        let cleaned = collapse_ws(buf);
        buf.clear();
        if cleaned.is_empty() {
            return;
        }
        spans.push(VerseSpan {
            verse,
            text: cleaned,
            red_letter,
            show_number: *show_number,
        });
        *show_number = false;
    };

    let flush_block = |blocks: &mut Vec<ChapterBlock>,
                       kind: &mut Option<BlockKind>,
                       spans: &mut Vec<VerseSpan>,
                       buf: &mut String,
                       verse: u16,
                       red_letter: bool,
                       show_number: &mut bool| {
        let Some(k) = kind.take() else {
            buf.clear();
            spans.clear();
            return;
        };
        match k {
            BlockKind::Heading => {
                let text = collapse_ws(buf).trim().to_string();
                buf.clear();
                spans.clear();
                if !text.is_empty() {
                    blocks.push(ChapterBlock::Heading(text));
                }
            }
            BlockKind::CrossRef => {
                let text = collapse_ws(buf).trim().to_string();
                buf.clear();
                spans.clear();
                if !text.is_empty() {
                    blocks.push(ChapterBlock::CrossRef(text));
                }
            }
            BlockKind::Paragraph => {
                flush_span(spans, buf, verse, red_letter, show_number);
                if !spans.is_empty() {
                    blocks.push(ChapterBlock::Paragraph(std::mem::take(spans)));
                }
            }
            BlockKind::Poetry(indent) => {
                flush_span(spans, buf, verse, red_letter, show_number);
                if !spans.is_empty() {
                    blocks.push(ChapterBlock::PoetryLine {
                        indent,
                        spans: std::mem::take(spans),
                    });
                }
            }
        }
    };

    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let Some(rel_end) = html[i..].find('>') else {
                break;
            };
            let tag_raw = &html[i + 1..i + rel_end];
            i += rel_end + 1;

            let trimmed = tag_raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('!') {
                continue;
            }
            let is_closing = trimmed.starts_with('/');
            let self_closing = trimmed.ends_with('/');
            let inner = trimmed.trim_start_matches('/').trim_end_matches('/').trim();
            let tag_name = inner
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();

            if skip_depth > 0 {
                if is_closing {
                    skip_depth = skip_depth.saturating_sub(1);
                } else if !self_closing {
                    skip_depth += 1;
                }
                continue;
            }

            if is_closing {
                match tag_name.as_str() {
                    "span" => {
                        if in_verse_label {
                            in_verse_label = false;
                        } else if in_red_letter {
                            flush_span(
                                &mut current_spans,
                                &mut current_text,
                                current_verse,
                                true,
                                &mut verse_number_pending,
                            );
                            in_red_letter = false;
                        }
                    }
                    "div" | "p" => {
                        flush_block(
                            &mut blocks,
                            &mut current_block,
                            &mut current_spans,
                            &mut current_text,
                            current_verse,
                            in_red_letter,
                            &mut verse_number_pending,
                        );
                    }
                    _ => {}
                }
                continue;
            }

            let class_attr = extract_attr(inner, "class").unwrap_or_default();
            let classes: Vec<&str> = class_attr.split_whitespace().collect();

            // Skip footnote / note popups so they never pollute reading text.
            if classes
                .iter()
                .any(|c| matches!(*c, "yv-n" | "note" | "f" | "x" | "ft" | "xt" | "yv-nlbl"))
            {
                if !self_closing {
                    skip_depth = 1;
                }
                continue;
            }

            if tag_name == "div" || tag_name == "p" {
                let detected = if classes.contains(&"r") {
                    Some(BlockKind::CrossRef)
                } else if classes
                    .iter()
                    .any(|c| matches!(*c, "s" | "s1" | "s2" | "s3" | "ms" | "ms1" | "sp" | "d"))
                {
                    Some(BlockKind::Heading)
                } else if classes.iter().any(|c| matches!(*c, "q2" | "q3" | "qr")) {
                    Some(BlockKind::Poetry(2))
                } else if classes
                    .iter()
                    .any(|c| matches!(*c, "q" | "q1" | "pi" | "pi1"))
                {
                    Some(BlockKind::Poetry(1))
                } else if classes
                    .iter()
                    .any(|c| matches!(*c, "p" | "m" | "nb" | "mi" | "pc" | "pm"))
                    || tag_name == "p"
                {
                    Some(BlockKind::Paragraph)
                } else {
                    None
                };

                if let Some(new_kind) = detected {
                    flush_block(
                        &mut blocks,
                        &mut current_block,
                        &mut current_spans,
                        &mut current_text,
                        current_verse,
                        in_red_letter,
                        &mut verse_number_pending,
                    );
                    current_block = Some(new_kind);
                }
            } else if tag_name == "span" {
                if classes.contains(&"yv-v")
                    && let Some(v_str) = extract_attr(inner, "v")
                    && let Ok(v_num) = v_str.parse::<u16>()
                {
                    flush_span(
                        &mut current_spans,
                        &mut current_text,
                        current_verse,
                        in_red_letter,
                        &mut verse_number_pending,
                    );
                    current_verse = v_num;
                    verse_number_pending = true;
                } else if classes.contains(&"yv-vlbl") {
                    if !self_closing {
                        in_verse_label = true;
                    }
                } else if classes.contains(&"wj") {
                    flush_span(
                        &mut current_spans,
                        &mut current_text,
                        current_verse,
                        in_red_letter,
                        &mut verse_number_pending,
                    );
                    if !self_closing {
                        in_red_letter = true;
                    }
                }
            } else if tag_name == "br" {
                current_text.push(' ');
            }
        } else {
            let next_tag = html[i..].find('<').map_or(html.len(), |off| i + off);
            let raw_text = &html[i..next_tag];
            i = next_tag;

            if skip_depth > 0 || in_verse_label {
                continue;
            }
            if current_block.is_none() && !raw_text.trim().is_empty() {
                current_block = Some(BlockKind::Paragraph);
            }
            current_text.push_str(&decode_entities(raw_text));
        }
    }

    flush_block(
        &mut blocks,
        &mut current_block,
        &mut current_spans,
        &mut current_text,
        current_verse,
        in_red_letter,
        &mut verse_number_pending,
    );

    ChapterDocument {
        book_usfm: book_usfm.to_string(),
        book_name: book_name.to_string(),
        chapter,
        translation_abbrev: translation_abbrev.to_string(),
        copyright: copyright.to_string(),
        blocks,
    }
}

fn extract_attr<'a>(tag_inner: &'a str, name: &str) -> Option<&'a str> {
    let pattern_dq = format!("{name}=\"");
    if let Some(start) = tag_inner.find(&pattern_dq) {
        let rest = &tag_inner[start + pattern_dq.len()..];
        if let Some(end) = rest.find('"') {
            return Some(&rest[..end]);
        }
    }
    let pattern_sq = format!("{name}='");
    if let Some(start) = tag_inner.find(&pattern_sq) {
        let rest = &tag_inner[start + pattern_sq.len()..];
        if let Some(end) = rest.find('\'') {
            return Some(&rest[..end]);
        }
    }
    None
}

fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out.trim().to_string()
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        if let Some(semi) = rest.find(';')
            && semi <= 12
        {
            let entity = &rest[1..semi];
            let decoded = match entity {
                "amp" => Some("&".to_string()),
                "lt" => Some("<".to_string()),
                "gt" => Some(">".to_string()),
                "quot" => Some("\"".to_string()),
                "apos" | "#39" => Some("'".to_string()),
                "nbsp" => Some(" ".to_string()),
                "ndash" => Some("\u{2013}".to_string()),
                "mdash" => Some("\u{2014}".to_string()),
                "lsquo" => Some("\u{2018}".to_string()),
                "rsquo" => Some("\u{2019}".to_string()),
                "ldquo" => Some("\u{201C}".to_string()),
                "rdquo" => Some("\u{201D}".to_string()),
                "hellip" => Some("\u{2026}".to_string()),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                        .map(|c| c.to_string())
                }
                _ if entity.starts_with('#') => entity[1..]
                    .parse::<u32>()
                    .ok()
                    .and_then(char::from_u32)
                    .map(|c| c.to_string()),
                _ => None,
            };
            if let Some(rep) = decoded {
                out.push_str(&rep);
                rest = &rest[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_youversion_philippians_html_with_headings_paragraphs_and_verses() {
        let html = r#"<div><div class="s1 yv-h">Greetings from Paul and Timothy</div><div class="r yv-h">(Colossians 1:1&ndash;2)</div><div class="p"><span class="yv-v" v="1"></span><span class="yv-vlbl">1</span> Paul and Timothy, servants of Christ Jesus,<span class="yv-n">footnote ignored</span></div><div class="p"><span class="yv-v" v="2"></span><span class="yv-vlbl">2</span> Grace and peace to you.</div><div class="q1"><span class="yv-v" v="3"></span><span class="yv-vlbl">3</span> <span class="wj">Blessed are the meek.</span></div></div>"#;

        let doc = parse_youversion_html("PHP", "Philippians", 1, "BSB", "Public Domain", html);
        assert_eq!(doc.blocks.len(), 5);
        assert_eq!(
            doc.blocks[0],
            ChapterBlock::Heading("Greetings from Paul and Timothy".into())
        );
        assert_eq!(
            doc.blocks[1],
            ChapterBlock::CrossRef("(Colossians 1:1\u{2013}2)".into())
        );
        assert_eq!(
            doc.blocks[2],
            ChapterBlock::Paragraph(vec![VerseSpan {
                verse: 1,
                text: "Paul and Timothy, servants of Christ Jesus,".into(),
                red_letter: false,
                show_number: true,
            }])
        );
        assert_eq!(
            doc.blocks[4],
            ChapterBlock::PoetryLine {
                indent: 1,
                spans: vec![VerseSpan {
                    verse: 3,
                    text: "Blessed are the meek.".into(),
                    red_letter: true,
                    show_number: true,
                }]
            }
        );
    }
}
