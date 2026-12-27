// SPDX-License-Identifier: MIT-0

//! Fences on `docs/evidence/`, the narrative store LAW-EVIDENCE-FILES requires.
//!
//! The law splits one artifact into three: rule data and one citation line per
//! revision row in the module, a fixed-shape row in the ledger, and the
//! quotations, URLs, retrieval dates, conflicts and residual risks in
//! `docs/evidence/<owner>.md`. Nothing tied those three together, so a moved
//! narrative could silently lose a row, a row could point at a file that does
//! not exist, and a file could outlive the row it was written for.
//!
//! Attribution runs through the module's own declaration: immediately above
//! every `revisions!` block, one `// Evidence: docs/evidence/<file>.md` line
//! (comma-separated when one timeline serves several rows, continued on the
//! next comment line when it wraps). Mapping modules to identities any other
//! way fails on the 23 identities whose timeline lives in a `history.rs`
//! sibling and on the ten modules whose single timeline serves several rows.

use super::{EVIDENCE_DIR, evidence_target, exchange_rows, market_hours_key_rows, wire_name};
use crate::support::date_opt;
use exchange_hours::Exchange;
use jiff::civil::Date;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// The schedule tree LAW-EVIDENCE-FILES governs: the ledger's owner modules,
/// their timeline siblings, and the synthetic profiles beside them.
const SCHEDULE_ROOTS: [&str; 3] = [
    "src/calendar/schedules",
    "src/calendar/futures_profile",
    "src/calendar/futures_profile.rs",
];

/// Longest run of plain `//` lines a migrated schedule module may carry.
///
/// Doc comments are exempt: `missing_docs` requires them and they document the
/// item, not the evidence. A longer plain-comment run is narrative, and
/// narrative belongs in the evidence file.
const MAX_COMMENT_RUN: usize = 6;

/// Schedule modules whose narrative has not moved yet.
///
/// The list drained to empty on 2026-10-02 UTC — every schedule module's
/// narrative now lives in its evidence file. It stays as the fence: a listed
/// module is skipped by `modules_carry_no_narrative`, an unlisted one is
/// asserted, and the list only ever shrinks — that is what makes "a new module
/// never carries one" a fence rather than a hope. Tracked as issue #85.
const NARRATIVE_DEBT: [&str; 0] = [];

/// Sections every evidence file carries, in order.
const REQUIRED_SECTIONS: [&str; 4] = [
    "## Ledger basis (moved from docs/schedules/verification.md on ",
    "## Revision rows",
    "## Sources",
    "## Gaps and residual risks",
];

/// One `revisions!` block, with the evidence files its module declares for it.
///
/// Shared with the coverage-inventory fence, which locates a served row's
/// normal-week timeline by module and static binding; the fields are test-side
/// helpers, not a production surface (TEST-LAYOUT).
pub(super) struct RevisionBlock {
    /// The module's repository-relative path, as the inventory's Owner links
    /// name it.
    pub(super) module: String,
    /// The static identifier the block is bound to (`static REVISIONS:
    /// &[Revision] = revisions![`), empty when the block is not a static
    /// binding.
    pub(super) binding: String,
    /// The evidence files the block's comment run declares.
    pub(super) files: Vec<String>,
    /// The block's rows, in source order — the `revisions!` macro compiles an
    /// ascending-order assertion in, so source order is effective-day order.
    pub(super) rows: Vec<RevisionRow>,
}

/// One `revisions!` tuple: its effective day and its citation literal.
pub(super) struct RevisionRow {
    /// The effective day, `YYYY-MM-DD`.
    pub(super) day: String,
    /// The citation literal the row carries.
    pub(super) citation: String,
}

/// Whether a file name is a Markdown file.
fn is_markdown(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// Every `.rs` file under the schedule tree, sorted.
fn schedule_sources() -> Vec<PathBuf> {
    let root = repository_root();
    let mut sources = Vec::new();
    for entry in SCHEDULE_ROOTS {
        collect_rust_files(&root.join(entry), &mut sources);
    }
    sources.sort();
    sources
}

fn collect_rust_files(path: &Path, into: &mut Vec<PathBuf>) {
    if path.is_file() {
        if path.extension().is_some_and(|extension| extension == "rs") {
            into.push(path.to_path_buf());
        }
        return;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries {
        let entry = entry.expect("schedule tree must be readable");
        collect_rust_files(&entry.path(), into);
    }
}

/// Every `.rs` file in the crate, sorted: `revisions!` blocks are fenced
/// wherever they live, not only inside the schedule tree.
fn crate_sources() -> Vec<PathBuf> {
    let mut sources = Vec::new();
    collect_rust_files(&repository_root().join("src"), &mut sources);
    sources.sort();
    sources
}

fn relative(path: &Path) -> String {
    path.strip_prefix(repository_root())
        .expect("source file must live in the repository")
        .to_string_lossy()
        .replace('\\', "/")
}

/// Returns the contiguous `//` comment run immediately above a declaration.
///
/// `prefix` ends at the `revisions![` token, so the walk steps over the binding
/// line the macro sits on and any attribute stacked on it — nothing else — then
/// collects the comment run and stops at the first line that is neither.
fn comment_run(prefix: &str) -> Vec<String> {
    let mut lines: Vec<&str> = prefix.lines().collect();
    if lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    let mut run = Vec::new();
    let mut in_comments = false;
    for (position, line) in lines.iter().rev().enumerate() {
        let trimmed = line.trim();
        if !in_comments {
            if trimmed.starts_with("//") {
                in_comments = true;
            } else if position == 0 || trimmed.starts_with('#') {
                // Only the `static … =` line the macro is bound to, and any
                // attribute stacked on it, may be stepped over. Anything else
                // ends the run, so a block with no declaration of its own
                // cannot inherit the preceding block's.
                continue;
            } else {
                break;
            }
        }
        if trimmed.starts_with("//") {
            run.push(trimmed.to_owned());
        } else {
            break;
        }
    }
    run.reverse();
    run
}

/// Parses the one `// Evidence:` declaration out of a comment run.
fn declared_evidence_files(run: &[String], module: &str) -> Vec<String> {
    const MARKER: &str = "// Evidence:";
    let declarations = run
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with(MARKER))
        .collect::<Vec<_>>();
    assert_eq!(
        declarations.len(),
        1,
        "every revisions! block needs exactly one `// Evidence:` line above it: {module}"
    );
    let (mut index, first) = declarations[0];
    let mut declaration = first[MARKER.len()..].trim().to_owned();
    // A long declaration wraps onto the next comment line; the break is only
    // legal after a comma, so the continuation is unambiguous.
    while declaration.ends_with(',') && index + 1 < run.len() {
        index += 1;
        declaration.push(' ');
        declaration.push_str(run[index].trim_start_matches('/').trim());
    }
    declaration
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            let name = entry
                .strip_prefix("docs/evidence/")
                .expect("declared evidence path must live under docs/evidence/");
            assert!(
                is_markdown(name) && !name.contains('/'),
                "declared evidence path must name one Markdown file: {entry} ({module})"
            );
            name.to_owned()
        })
        .collect()
}

/// Replaces every `//` line comment outside a string literal with spaces of
/// the same byte length, so a scanner that reads a macro body as text reads
/// only the code (issue #174): a comment's prose — however parenthesised — can
/// become neither a row nor a bracket nor a field, and a trailing `]` in a
/// comment can no longer end a block early. Offsets into the result index the
/// input identically.
fn strip_line_comments(text: &str) -> String {
    let mut stripped = String::with_capacity(text.len());
    let mut characters = text.char_indices().peekable();
    let mut in_string = false;
    let mut escaped = false;
    while let Some((_, character)) = characters.next() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            stripped.push(character);
            continue;
        }
        match character {
            '"' => {
                in_string = true;
                stripped.push(character);
            }
            '/' if characters.peek().is_some_and(|&(_, next)| next == '/') => {
                characters.next();
                stripped.push_str("  ");
                for (_, commented) in characters.by_ref() {
                    if commented == '\n' {
                        stripped.push(commented);
                        break;
                    }
                    stripped.extend(std::iter::repeat_n(' ', commented.len_utf8()));
                }
            }
            _ => stripped.push(character),
        }
    }
    stripped
}

/// Returns the body of the `revisions![ … ]` invocation starting at `text`.
fn macro_body(text: &str) -> &str {
    let open = text.find('[').expect("revisions! must open its bracket");
    let mut depth = 0_usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut close = None;
    for (index, character) in text.char_indices().skip(open) {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match character {
            '"' => in_string = true,
            '[' => depth = depth.saturating_add(1),
            ']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    close = Some(index);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close.expect("revisions! block must close its bracket");
    &text[open.saturating_add(1)..close]
}

/// Splits a tuple body on the commas that separate its fields.
fn tuple_fields(tuple: &str) -> Vec<&str> {
    let mut fields = Vec::new();
    let mut depth = 0_usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut start = 0_usize;
    for (index, character) in tuple.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match character {
            '"' => in_string = true,
            '(' | '[' | '{' => depth = depth.saturating_add(1),
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                fields.push(tuple[start..index].trim());
                start = index.saturating_add(1);
            }
            _ => {}
        }
    }
    fields.push(tuple[start..].trim());
    fields.retain(|field| !field.is_empty());
    fields
}

/// Splits a macro body into its top-level `( … )` tuples.
///
/// Reads the tuples rather than the source lines because rustfmt wraps most of
/// them across five lines; paren matching survives that, survives a literal
/// that itself contains a comma or a bracket, and survives a nested call in a
/// field — a holiday row's `early_close(12 * 3_600)` kind.
fn macro_tuples(body: &str) -> Vec<&str> {
    let mut tuples = Vec::new();
    let mut depth = 0_usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut start = 0_usize;
    for (index, character) in body.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match character {
            '"' => in_string = true,
            '(' => {
                depth = depth.saturating_add(1);
                if depth == 1 {
                    start = index.saturating_add(1);
                }
            }
            ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    tuples.push(&body[start..index]);
                }
            }
            _ => {}
        }
    }
    tuples
}

/// Parses every tuple of one `revisions!` body.
fn revision_rows(body: &str) -> Vec<RevisionRow> {
    macro_tuples(body)
        .into_iter()
        .map(parse_revision_tuple)
        .collect()
}

fn parse_revision_tuple(tuple: &str) -> RevisionRow {
    let fields = tuple_fields(tuple);
    assert!(
        fields.len() >= 5,
        "a revisions! tuple is (year, month, day, profile, citation): {tuple}"
    );
    let year: i32 = fields[0].parse().expect("revision year must be an integer");
    let month: u32 = fields[1]
        .parse()
        .expect("revision month must be an integer");
    let day: u32 = fields[2].parse().expect("revision day must be an integer");
    let citation = fields
        .last()
        .expect("a tuple has fields")
        .strip_prefix('"')
        .and_then(|literal| literal.strip_suffix('"'))
        .expect("a revisions! tuple ends with its citation literal");
    RevisionRow {
        day: format!("{year:04}-{month:02}-{day:02}"),
        citation: citation.to_owned(),
    }
}

/// Every `revisions!` block in the crate, in file order, with the static each
/// is bound to.
pub(super) fn revision_blocks() -> Vec<RevisionBlock> {
    let mut blocks = Vec::new();
    for path in crate_sources() {
        let text = fs::read_to_string(&path).expect("source file must be readable");
        let scanned = strip_line_comments(&text);
        let module = relative(&path);
        let mut searched = 0_usize;
        while let Some(offset) = scanned[searched..].find("revisions![") {
            let start = searched.saturating_add(offset);
            let run = comment_run(&text[..start]);
            blocks.push(RevisionBlock {
                binding: static_binding(&scanned[..start]),
                module: module.clone(),
                files: declared_evidence_files(&run, &module),
                rows: revision_rows(macro_body(&scanned[start..])),
            });
            searched = start.saturating_add("revisions![".len());
        }
    }
    blocks
}

/// The static identifier a `revisions!` block is bound to, read backwards from
/// the macro token: `static NAME: &[Revision] = revisions![` (the binding may
/// carry `pub(crate)`). Empty when the prefix does not name a static, which no
/// shipped block does; the inventory fence asserts the bindings it needs.
fn static_binding(prefix: &str) -> String {
    let Some(static_at) = prefix.rfind("static ") else {
        return String::new();
    };
    prefix[static_at + "static ".len()..]
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect()
}

/// One `holidays!` block, with the evidence files its module declares for it.
struct HolidayBlock {
    module: String,
    /// The module's own source, so a row naming a static block slice can be
    /// resolved to the instants that slice declares — in this module, or, when
    /// the row imports the slice, in the module that declares it.
    source: String,
    files: Vec<String>,
    coverage: Vec<String>,
    rows: Vec<HolidayRow>,
}

/// One `holidays!` tuple, reduced to what the evidence file has to record.
#[derive(Debug, PartialEq, Eq)]
struct HolidayRow {
    day: String,
    kind: String,
    document: String,
}

/// Returns whether the byte at `offset` sits on a comment line.
///
/// `holidays/builder.rs` prints a worked invocation inside the macro's own doc
/// comment, and the macro's arms name its own tokens; neither is a table.
fn on_comment_line(text: &str, offset: usize) -> bool {
    let line_start = text[..offset].rfind('\n').map_or(0, |index| index + 1);
    text[line_start..offset].trim_start().starts_with("//")
}

/// Parses the `coverage: [(y, m, d) ..= (y, m, d), …]` clause of one block.
///
/// Returns each audited window as `"<first>..<last>"`, in source order: the
/// built-in tables ship one window per audited operator era, and a gap between
/// two of them is a span no document audited.
fn holiday_coverage(body: &str, module: &str) -> Vec<String> {
    let opened = body.split_once("coverage:");
    assert!(
        opened.is_some(),
        "{module}: a holidays! block must declare its coverage window"
    );
    let clause = opened
        .expect("the coverage clause was just asserted present")
        .1;
    let closed = clause.split_once("rows:");
    assert!(
        closed.is_some(),
        "{module}: a holidays! block must declare its rows"
    );
    let bounds = macro_tuples(closed.expect("the rows list was just asserted present").0);
    assert!(
        !bounds.is_empty() && bounds.len().is_multiple_of(2),
        "{module}: coverage lists one or more `(year, month, day) ..= (year, month, day)` windows"
    );
    let day = |tuple: &str| {
        let fields = tuple_fields(tuple);
        assert_eq!(
            fields.len(),
            3,
            "{module}: a coverage bound reads `(year, month, day)`: {tuple}"
        );
        let year: i32 = fields[0].parse().expect("coverage year must be an integer");
        let month: u32 = fields[1]
            .parse()
            .expect("coverage month must be an integer");
        let date: u32 = fields[2].parse().expect("coverage day must be an integer");
        format!("{year:04}-{month:02}-{date:02}")
    };
    bounds
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| format!("{}..{}", day(pair[0]), day(pair[1])))
        .collect()
}

/// Parses the `rows: [ … ]` list of one block, with the module's own named
/// instants substituted in.
///
/// A family may name an instant it uses twice as a `const … : u32`, so the kind
/// has to be reduced to arithmetic before it can be compared with prose. Only
/// the module-local definitions are substituted; an unresolved name is a failed
/// assertion in `stated_instants` rather than a silently skipped row.
fn holiday_rows(body: &str, module_source: &str) -> Vec<HolidayRow> {
    let mut constants: Vec<(String, String)> = module_source
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("const ")?;
            let (name, definition) = rest.split_once(':')?;
            let (_, value) = definition.split_once('=')?;
            let value = value.trim().trim_end_matches(';').trim();
            Some((name.trim().to_owned(), value.to_owned()))
        })
        .collect();
    // `SECONDS_PER_DAY` and friends live in `fences.rs` and are not instants;
    // substituting them can only ever turn a valid row into a comparison this
    // fence rejects, so they are left alone.
    constants.retain(|(name, _)| name != "SECONDS_PER_DAY");
    // Longest first: `NOON` is a prefix of `QUARTER_PAST_NOON`, so substituting
    // the short name first would leave `QUARTER_PAST_12 * 3_600`.
    constants.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let reduce = |kind: &str| {
        let mut reduced = kind.to_owned();
        for (name, value) in &constants {
            reduced = reduced.replace(name.as_str(), value.as_str());
        }
        reduced
    };

    let list = body
        .split_once("rows:")
        .expect("a holidays! block must declare its rows")
        .1;
    macro_tuples(macro_body(list))
        .into_iter()
        .map(|tuple| {
            let fields = tuple_fields(tuple);
            assert_eq!(
                fields.len(),
                6,
                "a holidays! tuple is (year, month, day, kind, tier, document): {tuple}"
            );
            let year: i32 = fields[0].parse().expect("holiday year must be an integer");
            let month: u32 = fields[1].parse().expect("holiday month must be an integer");
            let day: u32 = fields[2].parse().expect("holiday day must be an integer");
            let document = fields[5]
                .strip_prefix('"')
                .and_then(|literal| literal.strip_suffix('"'))
                .expect("a holidays! tuple ends with its document-id literal");
            HolidayRow {
                day: format!("{year:04}-{month:02}-{day:02}"),
                kind: reduce(fields[3]),
                document: document.to_owned(),
            }
        })
        .collect()
}

/// A `//` comment inside a `rows:` list changes nothing the fence reads
/// (issue #174): a comment carrying parentheses must not become a row tuple,
/// and one carrying a bracket must not end the list early — both silently
/// changed what the fence verified before the scanners read comment-stripped
/// text. The trailing `]` in the last comment is the case that used to
/// truncate the list and drop the row after it.
#[test]
fn a_parenthesised_comment_parses_to_the_same_rows_as_none() {
    let module = "const NINE_THIRTY: u32 = 9 * 3_600 + 30 * 60;\n";
    let without = "rows: [\n\
        \x20(2025, 1, 9, early_close(NINE_THIRTY), T2, \"DOC-1\"),\n\
        \x20(2026, 1, 1, Closed, T2, \"DOC-2\"),\n\
        \x20]\n";
    let with = "rows: [ // the list (all trade dates)\n\
        \x20// 2025-01-09 (09:30 NY)\n\
        \x20(2025, 1, 9, early_close(NINE_THIRTY), T2, \"DOC-1\"), // (New York)\n\
        \x20// the next row closes] the family for the day\n\
        \x20(2026, 1, 1, Closed, T2, \"DOC-2\"),\n\
        \x20]\n";
    let expected = holiday_rows(without, module);
    let commented = holiday_rows(&strip_line_comments(with), module);
    assert_eq!(
        commented, expected,
        "a comment must not change the rows a fence reads"
    );
    assert_eq!(expected.len(), 2, "the fixture must carry both rows");
}

/// Every `holidays!` block in the crate, with its declared evidence files.
///
/// Empty while no family table ships, which is what makes the two fences below
/// pass trivially in the wave that introduces them.
fn holiday_blocks() -> Vec<HolidayBlock> {
    const MARKER: &str = "holidays! {";
    let mut blocks = Vec::new();
    for path in crate_sources() {
        let text = fs::read_to_string(&path).expect("source file must be readable");
        let scanned = strip_line_comments(&text);
        let module = relative(&path);
        let mut searched = 0_usize;
        while let Some(offset) = scanned[searched..].find(MARKER) {
            let start = searched.saturating_add(offset);
            searched = start.saturating_add(MARKER.len());
            if on_comment_line(&text, start) {
                continue;
            }
            let body = &scanned[start..];
            blocks.push(HolidayBlock {
                module: module.clone(),
                source: scanned.clone(),
                files: declared_evidence_files(&comment_run(&text[..start]), &module),
                coverage: holiday_coverage(body, &module),
                rows: holiday_rows(body, &scanned),
            });
        }
    }
    blocks
}

/// Returns a `## Holidays` subsection's body, from `### <year>` to the next
/// `### ` heading.
fn holiday_year<'a>(holidays: &'a str, year: &str) -> Option<&'a str> {
    let (_, rest) = holidays.split_once(&format!("\n### {year}\n"))?;
    Some(rest.split("\n### ").next().unwrap_or(rest))
}

/// LAW-EVIDENCE-FILES for holiday rows: a row ships only with its quotation.
///
/// The module carries the trade date, the kind, the tier and the document id;
/// the evidence file carries the instant as the operator printed it, the
/// document's URL and capture, and the event-date-to-trade-date conversion
/// that produced the row. This fence ties the two together in the forward
/// direction, per family and per year — the unit a LAW-WATCH review works in;
/// `every_evidence_holiday_line_exists_in_its_module` closes the reverse
/// direction.
#[test]
fn every_holiday_row_appears_in_its_evidence_file() {
    let files = evidence_files();

    for block in holiday_blocks() {
        for name in &block.files {
            let text = files.get(name).unwrap_or_else(|| {
                panic!("{} declares a missing evidence file: {name}", block.module)
            });
            let holidays = section(text, "## Holidays").unwrap_or_else(|| {
                panic!(
                    "{name} must carry a `## Holidays` section: {} ships holiday rows",
                    block.module
                )
            });
            for row in &block.rows {
                let year = row
                    .day
                    .get(..4)
                    .expect("a formatted holiday day opens with its year");
                let body = holiday_year(holidays, year).unwrap_or_else(|| {
                    panic!("{name} must carry a `### {year}` holiday subsection")
                });
                let prefix = format!("| {} |", row.day);
                let recorded = body
                    .lines()
                    .find(|line| line.starts_with(&prefix))
                    .unwrap_or_else(|| {
                        panic!(
                            "{name} does not record the {} holiday row of {} under `### {year}`",
                            row.day, block.module
                        )
                    });
                assert!(
                    recorded.contains(&format!("`{}`", row.document)),
                    "{name}'s {} row does not cite the module's document id `{}`: {recorded}",
                    row.day,
                    row.document
                );
            }
        }
    }
}

/// One row of an evidence file's fixed-shape `### Documents` table.
struct DocumentRow {
    id: String,
    window: String,
    sha: String,
    /// The id's `@label` timestamp without the `@`: `YYYY-MM-DD`, or the full
    /// capture instant `YYYY-MM-DDTHH:MM:SSZ` where a row states one.
    label: Option<String>,
    /// The Wayback timestamp in the replay URL's `/web/<digits>…` prefix, at
    /// day (`YYYYMMDD`) or instant (`YYYYMMDDHHMMSS`) precision; `None` for a
    /// live operator URL.
    wayback: Option<String>,
    /// The day of the first timestamp the capture-or-retrieval cell states —
    /// the archive capture for a replay, the retrieval for a live fetch.
    capture_day: String,
    /// That timestamp's instant, normalized to `YYYY-MM-DDTHH:MM:SSZ`, when
    /// the cell states seconds.
    capture_instant: Option<String>,
}

/// The first timestamp a capture-or-retrieval cell states.
///
/// A cell may state two timestamps — an archive capture plus the later
/// retrieval that saved the bytes (`archive capture … (retrieved …)`) — and
/// only the first is the capture stamp a row's label and replay URL must
/// agree with, so the scanner takes the earliest match. The shipped grammars
/// are enumerated in `the_documents_stamp_parsers_read_every_shipped_grammar`;
/// a cell matching none of them fails the parse in `document_rows`.
struct CaptureStamp {
    day: String,
    instant: Option<String>,
}

impl CaptureStamp {
    fn new(day: String, instant: Option<String>) -> CaptureStamp {
        CaptureStamp { day, instant }
    }

    /// Reads a 14-digit Wayback stamp, `YYYYMMDDHHMMSS`.
    fn from_wayback(digits: &str) -> CaptureStamp {
        let day = format!("{}-{}-{}", &digits[..4], &digits[4..6], &digits[6..8]);
        CaptureStamp {
            instant: (digits.len() == 14).then(|| {
                format!(
                    "{day}T{}:{}:{}Z",
                    &digits[8..10],
                    &digits[10..12],
                    &digits[12..14]
                )
            }),
            day,
        }
    }
}

/// True when `count` ASCII digits sit at `at`.
fn digits_at(text: &str, at: usize, count: usize) -> bool {
    text.as_bytes()
        .get(at..at + count)
        .is_some_and(|bytes| bytes.iter().all(u8::is_ascii_digit))
}

/// True when the bytes of `pattern` sit at `at`.
fn literal_at(text: &str, at: usize, pattern: &str) -> bool {
    text.as_bytes().get(at..at + pattern.len()) == Some(pattern.as_bytes())
}

/// True when a `YYYY-MM-DD` calendar day sits at `at`.
fn calendar_day_at(text: &str, at: usize) -> bool {
    digits_at(text, at, 4)
        && literal_at(text, at + 4, "-")
        && digits_at(text, at + 5, 2)
        && literal_at(text, at + 7, "-")
        && digits_at(text, at + 8, 2)
}

/// True when an ISO instant, `YYYY-MM-DDTHH:MM[:SS]Z`, sits at `at`.
fn iso_instant_at(text: &str, at: usize, seconds: bool) -> bool {
    calendar_day_at(text, at)
        && literal_at(text, at + 10, "T")
        && digits_at(text, at + 11, 2)
        && literal_at(text, at + 13, ":")
        && digits_at(text, at + 14, 2)
        && (if seconds {
            literal_at(text, at + 16, ":")
                && digits_at(text, at + 17, 2)
                && literal_at(text, at + 19, "Z")
        } else {
            literal_at(text, at + 16, "Z")
        })
}

/// True when a prose instant, `YYYY-MM-DD HH:MM[:SS] UTC`, sits at `at`.
fn space_instant_at(text: &str, at: usize, seconds: bool) -> bool {
    calendar_day_at(text, at)
        && literal_at(text, at + 10, " ")
        && digits_at(text, at + 11, 2)
        && literal_at(text, at + 13, ":")
        && digits_at(text, at + 14, 2)
        && (if seconds {
            literal_at(text, at + 16, ":")
                && digits_at(text, at + 17, 2)
                && literal_at(text, at + 19, " UTC")
        } else {
            literal_at(text, at + 16, " UTC")
        })
}

/// Scans a capture-or-retrieval cell for its first timestamp.
///
/// At each position the specific shapes are tried before the bare day, so an
/// instant cell yields its instant and only a day-level cell yields `None`.
/// A minute-precision instant (`live retrieval …T04:30Z`, `… 04:20 UTC`)
/// states no seconds, and every instant-level comparison needs them, so it is
/// reduced to its day.
fn first_capture_stamp(cell: &str) -> Option<CaptureStamp> {
    let bytes = cell.as_bytes();
    for at in 0..bytes.len() {
        // The replay grammar states its capture as the raw 14-digit archive
        // stamp in backticks; the 64-hex digests a cell may also carry are
        // longer than fourteen digits, so the closing backtick distinguishes
        // a stamp from them.
        if bytes[at] == b'`' && digits_at(cell, at + 1, 14) && bytes.get(at + 15) == Some(&b'`') {
            return Some(CaptureStamp::from_wayback(&cell[at + 1..at + 15]));
        }
        if iso_instant_at(cell, at, true) {
            return Some(CaptureStamp::new(
                cell[at..at + 10].to_owned(),
                Some(cell[at..at + 20].to_owned()),
            ));
        }
        if iso_instant_at(cell, at, false) || space_instant_at(cell, at, false) {
            return Some(CaptureStamp::new(cell[at..at + 10].to_owned(), None));
        }
        if space_instant_at(cell, at, true) {
            return Some(CaptureStamp::new(
                cell[at..at + 10].to_owned(),
                Some(format!(
                    "{}T{}Z",
                    &cell[at..at + 10],
                    &cell[at + 11..at + 19]
                )),
            ));
        }
        if calendar_day_at(cell, at)
            && bytes
                .get(at + 10)
                .is_none_or(|byte| !byte.is_ascii_alphanumeric())
        {
            return Some(CaptureStamp::new(cell[at..at + 10].to_owned(), None));
        }
    }
    None
}

/// Reads a Documents id's `@label` timestamp, without the `@`.
///
/// The label is the id's final space-separated token: the capture day, or the
/// full capture instant where the row states one. An id with no `@` token
/// (`CME-SVC-2026-06-18`) carries no label; a token that opens with `@` and is
/// not one of the two shapes is a defect in the row.
fn document_label(id: &str, line: &str) -> Option<String> {
    let label = id.rsplit_once(' ')?.1.strip_prefix('@')?;
    assert!(
        calendar_day_at(label, 0) && label.len() >= 10,
        "a documents id's @label must open with its capture day: {line}"
    );
    if label.len() == 10 {
        return Some(label.to_owned());
    }
    assert!(
        label.len() == 20 && iso_instant_at(label, 0, true),
        "a documents id's @label is the capture day or the full instant, not \
         {label:?}: {line}"
    );
    Some(label.to_owned())
}

/// Reads a replay URL's Wayback timestamp, or `None` for a live operator URL.
///
/// The stamp is the digits of the `/web/<digits>…` prefix: eight for a
/// day-level replay, fourteen for an instant-level one. Wayback itself also
/// resolves shorter prefixes, but a row that states less than the day its
/// capture happened is exactly what the pairing fence must not accept
/// silently, so anything else fails the parse.
fn wayback_stamp(url: &str, line: &str) -> Option<String> {
    let rest = url.strip_prefix("https://web.archive.org/web/")?;
    let digits = rest
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>();
    assert!(
        digits.len() == 8 || digits.len() == 14,
        "a documents row's replay URL must state its capture at day or instant \
         precision: {line}"
    );
    Some(digits)
}

/// The `YYYY-MM-DD` day of a Wayback timestamp, `YYYYMMDD` or `YYYYMMDDHHMMSS`.
fn wayback_day(stamp: &str) -> String {
    format!("{}-{}-{}", &stamp[..4], &stamp[4..6], &stamp[6..8])
}

/// The full instant of a 14-digit Wayback timestamp, as `YYYY-MM-DDTHH:MM:SSZ`.
fn wayback_instant(stamp: &str) -> String {
    format!(
        "{}T{}:{}:{}Z",
        wayback_day(stamp),
        &stamp[8..10],
        &stamp[10..12],
        &stamp[12..14]
    )
}

/// The `### Documents` table of one evidence file, one entry per resolved id.
///
/// The table's shape is fixed — `| Document | Window | Replay or service URL |
/// Capture or retrieval, UTC | Tier | sha256 |` — so a resolution is
/// machine-readable and the fences below can be written at all. A left cell
/// may name several ids separated by `, ` when one artifact carries more than
/// one. Parsing also asserts each row's capture grammar: the `@label` shape,
/// the Wayback stamp's precision, and a capture-or-retrieval cell that states
/// a timestamp.
fn document_rows(text: &str) -> Vec<DocumentRow> {
    // An owner may carry more than one documents table — the CME families keep a
    // 2010-2012 table and a 2016-2018 one — so every table is read, in file
    // order, and a file with no such table is skipped by the caller.
    let mut rows = Vec::new();
    let mut remaining = text;
    while let Some(at) = remaining.find(DOCUMENT_TABLE_HEADER) {
        let table = &remaining[at + DOCUMENT_TABLE_HEADER.len()..];
        let end = table.find("\n\n").unwrap_or(table.len());
        for line in table[..end]
            .lines()
            .skip_while(|line| line.is_empty() || line.starts_with("|---"))
        {
            if !line.starts_with("| `") {
                break;
            }
            let cells = line
                .trim_start_matches('|')
                .split('|')
                .map(str::trim)
                .collect::<Vec<_>>();
            assert!(
                cells.len() >= 6,
                "a documents row reads {DOCUMENT_TABLE_HEADER}: {line}"
            );
            let window = cells[1].to_owned();
            let url = cells[2]
                .trim()
                .trim_start_matches('<')
                .trim_end_matches('>');
            assert!(
                url.starts_with("https://"),
                "a documents row resolves its id to an https URL, not {url:?}: {line}"
            );
            let sha = cells[5].trim_matches('`').to_owned();
            let capture = first_capture_stamp(cells[3]).unwrap_or_else(|| {
                panic!("a documents row's capture-or-retrieval cell must state a timestamp: {line}")
            });
            assert!(
                Date::strptime("%Y-%m-%d", &capture.day).is_ok(),
                "a documents row's capture stamp must be a real calendar day: {line}"
            );
            let wayback = wayback_stamp(url, line);
            if let Some(stamp) = &wayback {
                let day = format!("{}-{}-{}", &stamp[..4], &stamp[4..6], &stamp[6..8]);
                assert!(
                    Date::strptime("%Y-%m-%d", day).is_ok(),
                    "a documents row's Wayback stamp must be a real calendar day: {line}"
                );
            }
            for id in cells[0].split(", ") {
                let id = id.trim().trim_matches('`');
                rows.push(DocumentRow {
                    id: id.to_owned(),
                    window: window.clone(),
                    sha: sha.clone(),
                    label: document_label(id, line),
                    wayback: wayback.clone(),
                    capture_day: capture.day.clone(),
                    capture_instant: capture.instant.clone(),
                });
            }
        }
        remaining = &table[end..];
    }
    rows
}

/// The one shape a `### Documents` table may take.
///
/// Design memo section 3.2: an id resolves to **URL, capture time in UTC, sha256
/// and tier**, which is what the six columns carry.
const DOCUMENT_TABLE_HEADER: &str =
    "| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |";

/// Design memo section 3.2: document ids are unique repository-wide. An id that
/// resolves to two artifacts stops keying the bytes its row rests on, which is
/// the supersession-audit failure the id scheme exists to prevent (section 8.3,
/// D15/D16).
///
/// The id names the artifact, so for a CME service window it is
/// `CME-SVC-<first eventDate>` — never the trade date of a row that reads it,
/// which two families can reach out of two different windows.
#[test]
fn every_document_id_resolves_to_one_artifact_repository_wide() {
    let mut seen: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut resolved = 0_usize;
    for (name, text) in evidence_files() {
        for row in document_rows(&text) {
            resolved = resolved.saturating_add(1);
            let artifact = format!("{} / {}", row.window, row.sha);
            match seen.get(&row.id) {
                None => {
                    seen.insert(row.id.clone(), (artifact, name.clone()));
                }
                Some((first, first_file)) => {
                    assert_eq!(
                        *first, artifact,
                        "`{}` resolves to two artifacts: {first} in {first_file}, \
                         {artifact} in {name}",
                        row.id
                    );
                }
            }
        }
    }
    assert!(
        resolved > 0,
        "docs/evidence must carry at least one `### Documents` table"
    );
}

/// The inverse: one artifact, one id. Two ids on one sha256 make a supersession
/// undiscoverable by id, which is the same audit failure read the other way.
#[test]
fn every_artifact_carries_one_document_id() {
    let mut by_sha: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (name, text) in evidence_files() {
        for row in document_rows(&text) {
            match by_sha.get(&row.sha) {
                None => {
                    by_sha.insert(row.sha.clone(), (row.id.clone(), name.clone()));
                }
                Some((first, first_file)) => {
                    assert_eq!(
                        *first, row.id,
                        "sha256 `{}` carries two ids: `{first}` in {first_file}, `{}` in {name}",
                        row.sha, row.id
                    );
                }
            }
        }
    }
}

/// One Documents row tells one capture story, in three places.
///
/// Issue #191: the id fences above read ids, windows and digests, and none of
/// them read a row's capture-instant cell or checked that a row's Wayback URL
/// stamp matches its `@label` — the exact defect class #188 was, where a
/// revision's id was paired with another revision's capture and the whole
/// suite stayed green. This fence reads all three places a row states its
/// capture — the id's `@label`, the replay URL's Wayback stamp, and the
/// capture-or-retrieval cell — and requires every pair that is present to
/// agree: at day granularity always, and at full-instant granularity wherever
/// both sides state seconds. A row without a Wayback URL is a live retrieval,
/// exempt from the URL comparison but still dated by its cell; a few CFE rows
/// record only the UTC day of their fetch, which the fence accepts rather
/// than invent instants the research store does not hold
/// (LAW-NO-FABRICATED-DATES).
///
/// The fence is structural and consistency-only: it proves the row agrees
/// with itself. That the capture the row names is the capture the store holds
/// is the digest fence below, which recomputes each artifact's sha256 from the
/// research store's bytes.
#[test]
fn every_documents_row_pairs_one_label_url_and_capture() {
    let mut rows = 0_usize;
    let mut replays = 0_usize;
    let mut live = 0_usize;
    let mut labeled = 0_usize;
    let mut instant_pairs = 0_usize;
    for (name, text) in evidence_files() {
        for row in document_rows(&text) {
            rows = rows.saturating_add(1);
            if let Some(label) = &row.label {
                labeled = labeled.saturating_add(1);
                let day = &label[..10];
                if let Some(stamp) = &row.wayback {
                    assert_eq!(
                        wayback_day(stamp),
                        day,
                        "{name}: `{}` pairs @label {label} with the Wayback capture {}",
                        row.id,
                        wayback_day(stamp)
                    );
                }
                assert_eq!(
                    row.capture_day, day,
                    "{name}: `{}` pairs @label {label} with the capture cell's {}",
                    row.id, row.capture_day
                );
                if label.len() == 20 {
                    instant_pairs = instant_pairs.saturating_add(1);
                    if let Some(instant) = &row.capture_instant {
                        assert_eq!(
                            instant, label,
                            "{name}: `{}` pairs @label {label} with capture instant {instant}",
                            row.id
                        );
                    }
                    if let Some(stamp) = row.wayback.as_deref().filter(|stamp| stamp.len() == 14) {
                        assert_eq!(
                            wayback_instant(stamp),
                            *label,
                            "{name}: `{}` pairs @label {label} with Wayback instant {}",
                            row.id,
                            wayback_instant(stamp)
                        );
                    }
                }
            }
            match &row.wayback {
                Some(stamp) => {
                    replays = replays.saturating_add(1);
                    assert_eq!(
                        wayback_day(stamp),
                        row.capture_day,
                        "{name}: `{}` pairs the Wayback capture {} with the capture cell's {}",
                        row.id,
                        wayback_day(stamp),
                        row.capture_day
                    );
                    if stamp.len() == 14
                        && let Some(instant) = &row.capture_instant
                    {
                        instant_pairs = instant_pairs.saturating_add(1);
                        assert_eq!(
                            wayback_instant(stamp),
                            *instant,
                            "{name}: `{}` pairs Wayback instant {} with capture instant \
                             {instant}",
                            row.id,
                            wayback_instant(stamp)
                        );
                    }
                }
                None => live = live.saturating_add(1),
            }
        }
    }
    // The fence is only as good as the corpus it read: a parser that silently
    // stopped matching rows would pass vacuously, so the counts are pinned to
    // what the crate ships today.
    assert!(
        rows > 2_000,
        "the pairing fence read only {rows} documents rows; the shipped corpus is 2_307"
    );
    assert!(
        replays > 1_500,
        "the pairing fence read only {replays} Wayback replays; the shipped corpus is 1_900"
    );
    assert!(
        live > 300,
        "the pairing fence read only {live} live retrievals; the shipped corpus is 407"
    );
    assert!(
        labeled > 1_000,
        "the pairing fence read only {labeled} @labelled ids; the shipped corpus is 1_482"
    );
    assert!(
        instant_pairs > 2_000,
        "the pairing fence compared only {instant_pairs} instant pairs; the shipped corpus \
         compares 2_664"
    );
}

/// Every Documents row's digest cell is a sha256 hex string.
///
/// The hermetic half of the digest fences: without the research store (CI),
/// this still proves the cell is a well-formed lowercase digest. That the
/// digest is real bytes is the store fence below, which runs wherever the
/// store sits beside the checkout.
#[test]
fn every_documents_row_digest_is_a_sha256_digest() {
    let mut checked = 0_usize;
    for (name, text) in evidence_files() {
        for row in document_rows(&text) {
            checked = checked.saturating_add(1);
            assert!(
                row.sha.len() == 64
                    && row
                        .sha
                        .bytes()
                        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
                "{name}: `{}`'s digest cell must be 64 lowercase hex digits, not {:?}",
                row.id,
                row.sha
            );
        }
    }
    assert!(
        checked > 2_000,
        "the digest fence read only {checked} documents rows; the shipped corpus is 2_307"
    );
}

/// The research store's root, resolved in the order the audit chain needs:
/// `$EXCHANGE_HOURS_RESEARCH` where the checkout sits elsewhere, then the
/// public evidence repo's local clone (`../exchange-hours-evidence`, the
/// clone of `SharurTrading/exchange-hours-evidence` — the store's public
/// home), then the maintainer's working store
/// (`../exchange-hours-research`, the convention of
/// `docs/plans/2026-09-12-cme-trade-type-keys.md`). `None` when no candidate
/// holds a store: the caller decides whether that is a skip (a local quick
/// build) or a failure (CI, where the store must resolve).
fn research_store_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("EXCHANGE_HOURS_RESEARCH") {
        return Some(PathBuf::from(root));
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for name in ["exchange-hours-evidence", "exchange-hours-research"] {
        let candidate = manifest.join("..").join(name);
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    None
}

/// True under CI (the standard `CI` variable GitHub Actions sets to `true`).
fn running_in_ci() -> bool {
    std::env::var("CI").is_ok_and(|value| !value.is_empty() && value != "0")
}

/// Hashes every file under the research store, keyed by sha256.
///
/// The store's directory layout is per retrieval task and not uniform —
/// `INDEX.md` tables, `live_index.json`, bare saves — so the resolution a
/// review does by hand (find the artifact, recompute its sha256) is done here
/// by hashing everything once. A digest's entry holds every path whose bytes
/// produce it, because one artifact is often mirrored across task directories.
fn store_digest_map(root: &Path) -> BTreeMap<String, Vec<String>> {
    fn walk(root: &Path, dir: &Path, map: &mut BTreeMap<String, Vec<String>>) {
        for entry in fs::read_dir(dir).unwrap_or_else(|error| {
            panic!(
                "the research store must be readable at {}: {error}",
                dir.display()
            )
        }) {
            let path = entry
                .expect("a research store entry must be readable")
                .path();
            if path.is_dir() {
                // A checkout of the evidence repo carries git's own object
                // store; that is the mirror's metadata, not evidence.
                if path.file_name().is_some_and(|name| name == ".git") {
                    continue;
                }
                walk(root, &path, map);
            } else {
                let bytes = fs::read(&path)
                    .unwrap_or_else(|error| panic!("{} must be readable: {error}", path.display()));
                // sha2 0.11's `Digest::digest` returns a `hybrid_array::Array`,
                // which no longer implements `LowerHex`; encode the same
                // lowercase hex the digest is, byte for byte.
                let mut digest = String::with_capacity(64);
                for &byte in &Sha256::digest(&bytes) {
                    write!(digest, "{byte:02x}").expect("a String's write cannot fail");
                }
                let shown = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .display()
                    .to_string();
                map.entry(digest).or_default().push(shown);
            }
        }
    }
    let mut map = BTreeMap::new();
    walk(root, root, &mut map);
    map
}

/// Every Documents row's digest is the sha256 of bytes the research store
/// holds.
///
/// Issue #191 (b), made uniform: the id fences key artifacts by digest, and
/// until now a transplanted or corrupted digest cell failed only when the same
/// id or artifact appeared twice — a digest altered everywhere it appeared
/// passed the whole suite. This fence hashes every file under the research
/// store and requires each row's digest to be one of them; a digest that
/// resolves is by construction the bytes at the paths the failure message
/// prints, and a digest no store file produces is a defect in the row.
///
/// The store resolves through `research_store_root` above: the
/// `$EXCHANGE_HOURS_RESEARCH` env, then the local clone of the public
/// evidence repo (`../exchange-hours-evidence`, the checkout of
/// `SharurTrading/exchange-hours-evidence`), then the maintainer's working
/// store (`../exchange-hours-research`). A local quick build with none of the
/// three skips — the one documented environment exception, never a row-level
/// one. Under CI a skip is impossible: the evidence-audit workflow checks the
/// evidence repo out beside this repository and sets the variable, so an
/// unresolved store there is a bug and the fence fails loudly instead of
/// passing vacuously. Wherever the store is present, every Documents row in
/// every evidence file is checked, and the pins below keep the check from
/// passing vacuously over a truncated or misplaced store.
#[test]
fn every_documents_digest_is_the_research_store_bytes() {
    let Some(root) = research_store_root() else {
        assert!(
            !running_in_ci(),
            "the research store did not resolve under CI: the evidence-audit \
             workflow checks SharurTrading/exchange-hours-evidence out beside \
             this repository and sets $EXCHANGE_HOURS_RESEARCH to it, so a \
             skip here would make this fence vacuous"
        );
        // A local quick build without any store; the digest-shape fence
        // above still ran.
        return;
    };
    let store = store_digest_map(&root);
    assert!(
        store.len() > 4_000,
        "the research store at {} hashed to only {} distinct digests; the shipped store \
         hashes 4_985 files into 4_146",
        root.display(),
        store.len()
    );
    let mut rows = 0_usize;
    let mut resolved = BTreeSet::new();
    for (name, text) in evidence_files() {
        for row in document_rows(&text) {
            rows = rows.saturating_add(1);
            assert!(
                store.contains_key(&row.sha),
                "{name}: `{}`'s digest `{}` is no file in the research store at {}",
                row.id,
                row.sha,
                root.display()
            );
            resolved.insert(row.sha);
        }
    }
    assert!(
        rows > 2_000,
        "the store fence read only {rows} documents rows; the shipped corpus is 2_307"
    );
    assert!(
        resolved.len() > 300,
        "the store fence resolved only {} distinct digests; the shipped corpus resolves 380",
        resolved.len()
    );
}

/// The Documents stamp parsers read every capture grammar shipped rows use.
///
/// The pairing fence above is only as strong as these scanners: a grammar the
/// cell writers take up that the scanners stop matching would fail every parse
/// loudly (good), but a grammar the scanners silently misread — taking the
/// retrieval stamp for the capture stamp, say — would fence nothing. Each
/// shipped shape is pinned here with the stamp it must yield, first stamp
/// first for the cells that state two timestamps.
#[test]
fn the_documents_stamp_parsers_read_every_shipped_grammar() {
    // (capture-or-retrieval cell, first stamp's day, that stamp's instant)
    const GRAMMARS: [(&str, &str, Option<&str>); 10] = [
        (
            "2010-02-15T05:16:52Z",
            "2010-02-15",
            Some("2010-02-15T05:16:52Z"),
        ),
        (
            "archive capture 2016-01-08T20:30:07Z",
            "2016-01-08",
            Some("2016-01-08T20:30:07Z"),
        ),
        (
            "archive capture 2025-09-13T04:14:07Z (retrieved 2026-09-26T07:15:50Z)",
            "2025-09-13",
            Some("2025-09-13T04:14:07Z"),
        ),
        ("live retrieval 2026-09-12T04:30Z", "2026-09-12", None),
        (
            "Wayback `id_` replay of capture `20250523135551`, 2026-09-26 07:16:50 UTC",
            "2025-05-23",
            Some("2025-05-23T13:55:51Z"),
        ),
        ("retrieved 2026-09-21 UTC", "2026-09-21", None),
        ("retrieved 2026-09-12 04:20 UTC", "2026-09-12", None),
        (
            "retrieved live from the operator, 2026-09-26 07:21:21 UTC",
            "2026-09-26",
            Some("2026-09-26T07:21:21Z"),
        ),
        (
            "retrieved 2026-09-19 02:02-02:45 UTC (live)",
            "2026-09-19",
            None,
        ),
        ("retrieved 2026-09-12", "2026-09-12", None),
    ];
    for (cell, day, instant) in GRAMMARS {
        let stamp = first_capture_stamp(cell)
            .unwrap_or_else(|| panic!("the stamp scanner must read the shipped grammar {cell:?}"));
        assert_eq!(
            stamp.day, day,
            "the stamp scanner read the wrong day out of {cell:?}"
        );
        assert_eq!(
            stamp.instant.as_deref(),
            instant,
            "the stamp scanner read the wrong instant out of {cell:?}"
        );
    }

    // The label parser: the two shapes, and an id without a label.
    assert_eq!(
        document_label(
            "2017-memorial-day-holiday-schedule.xls @2017-05-05",
            "fixture",
        )
        .as_deref(),
        Some("2017-05-05")
    );
    assert_eq!(
        document_label("2010-new-years.pdf @2010-02-15T05:16:52Z", "fixture",).as_deref(),
        Some("2010-02-15T05:16:52Z")
    );
    assert_eq!(document_label("CME-SVC-2026-06-18", "fixture"), None);

    // The Wayback parser: day- and instant-level replays, and a live URL.
    assert_eq!(
        wayback_stamp(
            "https://web.archive.org/web/20170628id_/http://www.cmegroup.com/files/x.xls",
            "fixture",
        )
        .as_deref(),
        Some("20170628")
    );
    assert_eq!(
        wayback_stamp(
            "https://web.archive.org/web/20100215051652id_/http://www.cmegroup.com/files/x.pdf",
            "fixture",
        )
        .as_deref(),
        Some("20100215051652")
    );
    assert_eq!(
        wayback_stamp(
            "https://www.cmegroup.com/services/trading-hours-by-product?id=316",
            "fixture",
        ),
        None
    );
}

/// Every id a module cites is resolved exactly once in its evidence file's
/// `### Documents` table, so a citation always lands on bytes.
///
/// Scoped to the evidence files that carry such a table: the CME service
/// windows, whose date-shaped ids are the ones a rename can collide. Extending
/// the fixed shape to the remaining families is recorded in the research
/// store's `DECISIONS.md` as W1-ASM-7 and tracked as issue #98.
#[test]
fn every_cited_document_id_is_resolved_exactly_once() {
    let files = evidence_files();
    for block in holiday_blocks() {
        for name in &block.files {
            let text = files.get(name).unwrap_or_else(|| {
                panic!("{} declares a missing evidence file: {name}", block.module)
            });
            let rows = document_rows(text);
            if rows.is_empty() {
                continue;
            }
            for row in &block.rows {
                // `MARKET-DATA` is resolved from private market data
                // confirmed accurate; it is deliberately not published to the
                // research store.
                if row.document == "MARKET-DATA" {
                    continue;
                }
                let hits = rows
                    .iter()
                    .filter(|resolved| resolved.id == row.document)
                    .count();
                assert_eq!(
                    hits, 1,
                    "{name} resolves the document `{}` that {} cites for {} {hits} times, \
                     not once",
                    row.document, block.module, row.day
                );
            }
        }
    }
}

/// The reverse direction of the holiday evidence fence: an evidence file's
/// holiday table is a claim about the rows the crate ships, so a row that
/// leaves a module may not keep its quotation.
///
/// The forward fence only proves that every shipped row has evidence. It is
/// blind to a row dropped while a long table is reordered: the module stops
/// answering for that trade date, the evidence file still records it, and
/// nothing fails. Design memo section 3.3 asks for both directions, so require
/// every `| <trade date> |` line under a `## Holidays` heading to name a row of
/// a module that declares the file. A date the crate deliberately does not
/// carry is a declared gap, which is prose beside the year's table and never a
/// line in it.
#[test]
fn every_evidence_holiday_line_exists_in_its_module() {
    let mut by_file: BTreeMap<String, BTreeMap<String, BTreeSet<String>>> = BTreeMap::new();
    for block in holiday_blocks() {
        for name in &block.files {
            let shipped = by_file.entry(name.clone()).or_default();
            for row in &block.rows {
                shipped
                    .entry(row.day.clone())
                    .or_default()
                    .insert(row.document.clone());
            }
        }
    }

    for (name, text) in evidence_files() {
        let Some(holidays) = section(&text, "## Holidays") else {
            continue;
        };
        let shipped = by_file.get(&name);
        for line in holidays.lines().filter(|line| line.starts_with("| 2")) {
            let day = line
                .trim_start_matches('|')
                .split('|')
                .next()
                .map(str::trim)
                .expect("a holiday line carries at least one cell");
            let documents = shipped.and_then(|rows| rows.get(day)).unwrap_or_else(|| {
                panic!(
                    "{name} records a {day} holiday row that no holidays! block declaring \
                     the file ships: restore the row, or move the date to the year's gaps"
                )
            });
            assert!(
                documents
                    .iter()
                    .any(|document| line.contains(&format!("`{document}`"))),
                "{name}'s {day} row cites no document id the module ships for that \
                 trade date: {line}"
            );
        }
    }
}

/// A table's coverage window is a claim, so it is recorded where a reader can
/// check it.
///
/// Inside the window a date with no row means "audited and normal". That is a
/// statement about every date in the range, not only about the rows, so the
/// range itself has to be stated in the evidence file rather than inferred
/// from the module.
#[test]
fn every_holiday_table_states_its_coverage_window() {
    let files = evidence_files();

    for block in holiday_blocks() {
        let windows = block.coverage.join(", ");
        for name in &block.files {
            let text = files.get(name).unwrap_or_else(|| {
                panic!("{} declares a missing evidence file: {name}", block.module)
            });
            let holidays = section(text, "## Holidays").unwrap_or_else(|| {
                panic!(
                    "{name} must carry a `## Holidays` section: {} ships holiday rows",
                    block.module
                )
            });
            // Exactly one coverage declaration, and its date list must be the
            // table's own: the line may continue with the window's scope and
            // tier, but the text right after the marker is the list, and a
            // second declaration is a second claim.
            let expected = format!("**Coverage:** {windows}");
            let declarations = holidays
                .lines()
                .map(str::trim)
                .filter(|line| line.starts_with("**Coverage:**"))
                .collect::<Vec<_>>();
            assert_eq!(
                declarations.len(),
                1,
                "{name} must state {}'s coverage windows exactly once",
                block.module
            );
            // The list must be the whole list: the line may continue with the
            // window's scope and tier, but not with another window and not with
            // another bare date, either of which would be a coverage claim the
            // table does not make.
            let declared = declarations[0];
            let rest = declared
                .strip_prefix(&expected)
                .unwrap_or_else(|| {
                    panic!(
                        "{name} must state {}'s coverage windows as \
                         `**Coverage:** {windows}`, not {declared:?}",
                        block.module
                    )
                })
                .trim_start();
            assert!(
                rest.is_empty() || rest.starts_with('('),
                "{name} must state {}'s coverage windows as \
                 `**Coverage:** {windows}` followed by its scope, not {declared:?}",
                block.module
            );
            assert!(
                !rest.contains("20") || !rest.contains('-'),
                "{name} states a second coverage window ({declared:?}) that \
                 {} does not audit",
                block.module
            );
        }
    }
}

/// The module header names every window its `holidays!` block declares.
///
/// The fences above check *rows* against declared windows, so an **omitted**
/// window has nothing to fail against: the 2019-2021 wave updated every
/// `holidays!` summary in the eight family modules and none of their file
/// headers, and every fence stayed green. This is a drift alarm, not a prose
/// validator: each declared window's first and last year must appear somewhere
/// in the file's leading doc comment, which is the coverage statement a
/// consumer reads first.
///
/// A module that declares a single window is exempt from nothing — its years
/// are cheap to state — but a module whose header names them in any form
/// (`2019-2021`, `2019-01-01 .. 2021-12-31`) passes, because the check is that
/// the years are present, not that the prose matches a shape.
#[test]
fn every_holiday_module_header_names_its_declared_windows() {
    for block in holiday_blocks() {
        let text = fs::read_to_string(&block.module).expect("source file must be readable");
        // The file's leading comment block: the SPDX line, then the module doc.
        // It ends at the first line that is neither a comment nor blank.
        let mut documented = Vec::new();
        for line in text.lines() {
            if line.starts_with("//") {
                if line.starts_with("//!") {
                    documented.push(line);
                }
            } else if !line.trim().is_empty() {
                break;
            }
        }
        let header = documented.join("\n");
        assert!(
            !header.is_empty(),
            "{} declares a holidays! block and must carry a module header",
            block.module
        );
        for window in &block.coverage {
            let (first, last) = window
                .split_once("..")
                .unwrap_or_else(|| panic!("{}: a window is `first..last`: {window}", block.module));
            let years = [&first[..4], &last[..4]];
            for year in years {
                assert!(
                    header.contains(year),
                    "{} declares the {window} window and its module header does not name \
                     {year}: {header:?}",
                    block.module
                );
            }
        }
    }
}

/// The evidence file's own holiday tables must parse, whether or not a fence
/// above reached them.
///
/// The forward fences check the rows a module ships. This one checks the shape
/// of everything written under `## Holidays`, so a malformed row — a missing
/// document id, a tier LAW-PRIMARY-SOURCES does not admit for a holiday, a
/// date that is not an ISO day — fails even before the module that needs it
/// exists.
#[test]
fn every_evidence_holiday_line_is_well_formed() {
    for (name, text) in evidence_files() {
        let Some(holidays) = section(&text, "## Holidays") else {
            continue;
        };
        assert!(
            holidays.contains("**Coverage:** "),
            "{name}'s `## Holidays` section must open with its coverage window"
        );
        for line in holidays.lines().filter(|line| line.starts_with("| 2")) {
            let cells = line
                .trim_start_matches('|')
                .split('|')
                .map(str::trim)
                .collect::<Vec<_>>();
            assert!(
                cells.len() >= 6,
                "{name}: a holiday line reads \
                 `| trade date | kind | instant as printed | document | tier | derived from |`: \
                 {line}"
            );
            let day = cells[0];
            assert!(
                day.len() == 10 && Date::strptime("%Y-%m-%d", day).is_ok(),
                "{name}: a holiday line must open with a real ISO calendar date: {line}"
            );
            assert!(
                matches!(
                    cells[1],
                    "closed"
                        | "early close"
                        | "late open"
                        | "late open and early close"
                        | "replacement blocks"
                        | "unsourced"
                ),
                "{name}: a holiday line's kind must be one the crate can represent: {line}"
            );
            assert!(
                cells[3].starts_with('`') && cells[3].ends_with('`') && cells[3].len() > 2,
                "{name}: a holiday line must name its document id in backticks: {line}"
            );
            assert!(
                matches!(cells[4], "T1" | "T2"),
                "{name}: a holiday line must carry tier T1 or T2; \
                 LAW-PRIMARY-SOURCES admits nothing lower for a holiday row: {line}"
            );
            assert!(
                !cells[5].is_empty(),
                "{name}: a holiday line must record the operator event dates it was \
                 derived from: {line}"
            );
        }
    }
}

/// Splits `text` at the commas that are not inside a `{}` group.
///
/// A `use` tree nests (`use a::{b::C, d::{E, F}};`), so the comma that
/// separates two bindings is the one at the group's own depth.
fn split_top_level(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0_usize;
    let mut start = 0_usize;
    for (offset, character) in text.char_indices() {
        match character {
            '{' => depth = depth.saturating_add(1),
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&text[start..offset]);
                start = offset.saturating_add(1);
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

/// The `::`-separated segments of one `use` path fragment.
fn path_segments(path: &str) -> Vec<String> {
    path.split("::")
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Every binding one module's `use` statements introduce, as the full path that
/// names the item and the name the module then writes for it.
///
/// A slice may be imported plainly (`use …::SATURDAY_SESSION_BLOCKS;`), out of a
/// nested group (`use super::super::{…, globex_energy::SATURDAY_SESSION_BLOCKS,
/// …};`) or under an alias (`use …::SATURDAY_SESSION_BLOCKS as SATURDAY;`), so
/// all three forms have to reduce to `(path, binding)` before the module the
/// path names can be found and the declaration read out of it.
fn use_bindings(text: &str) -> Vec<(Vec<String>, String)> {
    /// Flattens one `use` tree under the path a group shares.
    fn flatten(tree: &str, prefix: &[String], into: &mut Vec<(Vec<String>, String)>) {
        for item in split_top_level(tree) {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            if let Some(open) = item.find('{') {
                let close = item
                    .rfind('}')
                    .expect("a use group must close on the statement that opens it");
                let head = item[..open].trim().trim_end_matches("::");
                let mut base = prefix.to_vec();
                base.extend(path_segments(head));
                flatten(&item[open.saturating_add(1)..close], &base, into);
                continue;
            }
            let (path, alias) = item
                .split_once(" as ")
                .map_or((item, None), |(path, alias)| (path, Some(alias.trim())));
            let mut segments = prefix.to_vec();
            segments.extend(path_segments(path));
            let Some(name) = segments.last() else {
                continue;
            };
            let binding = alias.map_or_else(|| name.clone(), str::to_owned);
            into.push((segments, binding));
        }
    }

    let mut bindings = Vec::new();
    let mut statement = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if statement.is_empty() {
            let Some(rest) = ["pub(crate) use ", "pub use ", "use "]
                .iter()
                .find_map(|head| trimmed.strip_prefix(head))
            else {
                continue;
            };
            statement.push_str(rest);
        } else {
            statement.push(' ');
            statement.push_str(trimmed);
        }
        if let Some(end) = statement.find(';') {
            flatten(&statement[..end], &[], &mut bindings);
            statement.clear();
        }
    }
    bindings
}

/// The segments below `src` that name one crate module.
///
/// `…/globex_energy.rs` and `…/globex_energy/mod.rs` are the same module, so
/// the trailing `mod` is dropped and the file stem is what usually names it.
fn module_segments(module: &str) -> Vec<String> {
    let path = module.strip_prefix("src/").unwrap_or(module);
    let path = path.strip_suffix(".rs").unwrap_or(path);
    let mut segments = path.split('/').map(str::to_owned).collect::<Vec<_>>();
    if segments.last().is_some_and(|segment| segment == "mod") {
        segments.pop();
    }
    segments
}

/// The candidate files a `use` path may resolve to, from one module.
///
/// `self`, `super` and `crate` are resolved against the importing module;
/// the uniform-path form (`use globex_energy::…`) names an item in scope, which
/// is a sibling module of the importing module or of one of its ancestors, so
/// each of those directories is tried in turn. The candidates are returned in
/// resolution order and the caller takes the first that declares the slice, so
/// an ambiguous path costs a lookup rather than a wrong answer.
fn use_candidates(path: &[String], module: &str) -> Vec<PathBuf> {
    let here = module_segments(module);
    let mut bases: Vec<Vec<String>> = Vec::new();
    let mut rest = path;
    match path.first().map(String::as_str) {
        Some("crate") => {
            bases.push(Vec::new());
            rest = &path[1..];
        }
        Some("self") => {
            bases.push(here.clone());
            rest = &path[1..];
        }
        Some("super") => {
            let mut base = here.clone();
            while rest.first().is_some_and(|segment| segment == "super") {
                base.pop();
                rest = &rest[1..];
            }
            bases.push(base);
        }
        _ => {
            let mut base = here.clone();
            loop {
                bases.push(base.clone());
                if base.pop().is_none() {
                    break;
                }
            }
        }
    }
    let mut candidates = Vec::new();
    for base in bases {
        let mut named = base;
        named.extend(rest.iter().cloned());
        let Some(stem) = named.pop() else {
            continue;
        };
        let mut parent = PathBuf::from("src");
        for segment in &named {
            parent.push(segment);
        }
        candidates.push(parent.join(format!("{stem}.rs")));
        candidates.push(parent.join(&stem).join("mod.rs"));
    }
    candidates
}

/// The source text that declares one named `ExceptionBlock` slice.
///
/// A `holidays!` block either declares the slice beside its rows or imports the
/// one its family already ships: `venues/comex.rs` and `venues/nymex.rs` route
/// the energy family and name its `globex_energy::SATURDAY_SESSION_BLOCKS`. The
/// lookup therefore reads the naming module first, then follows that module's
/// own `use` statements — through a re-export when one module passes the name
/// on, bounded by `depth`, and through a glob import — and reads the
/// declaration where it is written. A
/// slice that resolves nowhere returns `None`, which the caller asserts on: an
/// unresolvable slice is a defect, never a row that goes unchecked.
fn declaring_text(name: &str, module: &str, text: &str, depth: u32) -> Option<String> {
    let declaration = format!("static {name}: [ExceptionBlock;");
    if text.contains(&declaration) {
        return Some(text.to_owned());
    }
    if depth == 0 {
        return None;
    }
    for (path, binding) in use_bindings(text) {
        // A glob (`use globex_energy::*;`) may bring the slice in unnamed, so
        // the declaration is then looked for under the requested name in every
        // module the path names; any other binding has to be the name itself.
        let glob = binding == "*";
        if !glob && binding != name {
            continue;
        }
        let Some((last, module_path)) = path.split_last() else {
            continue;
        };
        let declared = if glob { name } else { last };
        for candidate in use_candidates(module_path, module) {
            let Ok(candidate_text) = fs::read_to_string(repository_root().join(&candidate)) else {
                continue;
            };
            let candidate_module = relative(&repository_root().join(&candidate));
            if let Some(found) =
                declaring_text(declared, &candidate_module, &candidate_text, depth - 1)
            {
                return Some(found);
            }
        }
    }
    None
}

/// Returns the instants one row's kind states, as `hh:mm` strings.
///
/// A `late_open_and_early_close` states both; a `Closed` or `Unsourced` row
/// states neither, because it names no boundary at all. The kind arrives as
/// source text, so the arithmetic is read rather than evaluated: every instant
/// in a `holidays!` row is written `h * 3_600 + m * 60`, `h * 3_600` or
/// `m * 60`, and a family's named constant has already been substituted away by
/// the time this runs only if the test resolved it — so an unresolved name is a
/// failed assertion rather than a silent skip.
///
/// `module` is the naming module's repository-relative path: a replacement row
/// may name a slice its module only imports, and the declaration is then read
/// from the module that ships it (`declaring_text`).
fn stated_instants(kind: &str, module: &str, module_text: &str) -> Vec<String> {
    /// Reads one `h * 3_600 + m * 60` (or `h * 3_600 + m * 60 + s`)
    /// expression as seconds since midnight. Some operators print half-day
    /// closes and auction-envelope slices at second granularity (NZX's
    /// 12:59:30 pre-close slice), so the parser must read the seconds term.
    fn seconds_since_midnight(expression: &str) -> u32 {
        expression
            .split('+')
            .map(|term| {
                let factors = term
                    .split('*')
                    .map(|factor| {
                        factor
                            .trim()
                            .replace('_', "")
                            .parse::<u32>()
                            .unwrap_or_else(|_| {
                                panic!("a holiday instant is an integer expression: {expression}")
                            })
                    })
                    .collect::<Vec<_>>();
                match factors.as_slice() {
                    [hours, 3_600] => hours * 3_600,
                    [count, 60] => count * 60,
                    [seconds] => *seconds,
                    _ => panic!(
                        "a holiday instant reads `h * 3_600 + m * 60` or \
                         `h * 3_600 + m * 60 + s`: {expression}"
                    ),
                }
            })
            .fold(0_u32, u32::saturating_add)
    }

    /// Reads the arguments of `name(a)` or `name(a, b)`.
    fn arguments<'a>(kind: &'a str, name: &str) -> Vec<&'a str> {
        kind.strip_prefix(name)
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or_else(|| panic!("a holiday kind reads `{name}…`: {kind}"))
            .split(',')
            .collect()
    }

    let stamp = |expression: &str| {
        let total = seconds_since_midnight(expression);
        if total.is_multiple_of(60) {
            format!("{:02}:{:02}", total / 3_600, (total % 3_600) / 60)
        } else {
            format!(
                "{:02}:{:02}:{:02}",
                total / 3_600,
                (total % 3_600) / 60,
                total % 60
            )
        }
    };
    match kind {
        // Both spellings occur in the crate: a module that imports the variant
        // writes `Closed`, one that does not writes `HolidayKind::Closed`.
        "Closed" | "Unsourced" | "HolidayKind::Closed" | "HolidayKind::Unsourced" => Vec::new(),
        text if text.starts_with("early_close(") => arguments(text, "early_close(")
            .iter()
            .map(|a| stamp(a))
            .collect(),
        text if text.starts_with("late_open_and_early_close(") => {
            arguments(text, "late_open_and_early_close(")
                .iter()
                .map(|a| stamp(a))
                .collect()
        }
        text if text.starts_with("late_open(") => arguments(text, "late_open(")
            .iter()
            .map(|a| stamp(a))
            .collect(),
        // A replacement row states its instants in a named `ExceptionBlock`
        // slice, so the instants it states are that slice's own opens and
        // closes. Reading them from the declaration rather than from the row
        // keeps the fence checking the family's real data: a row cannot name
        // instants the slice does not carry. The slice may be declared beside
        // the rows or imported from the family that owns the session, so the
        // declaration is resolved through the naming module's own `use`
        // statements rather than required to sit in the same file.
        text if text.starts_with("ReplacementBlocks(") => {
            let name = arguments(text, "ReplacementBlocks(").first().map_or_else(
                || panic!("a replacement row names its block slice: {text}"),
                |a| a.trim_start_matches('&').trim(),
            );
            let declaration = format!("static {name}: [ExceptionBlock;");
            let declaring = declaring_text(name, module, module_text, 4).unwrap_or_else(|| {
                panic!(
                    "{name} must be declared in {module}, or in a module {module} imports it \
                     from"
                )
            });
            let start = declaring
                .find(&declaration)
                .expect("the declaring text was found by its own declaration");
            let body = &declaring[start..];
            let end = body
                .find("];")
                .unwrap_or_else(|| panic!("{name}'s declaration must terminate"));
            let mut instants = Vec::new();
            let mut rest = &body[..end];
            while let Some(offset) = rest.find("ExceptionBlock::") {
                let call = &rest[offset + "ExceptionBlock::".len()..];
                let open = call.find('(').expect("a block constructor takes arguments");
                let close = call.find(')').expect("a block constructor closes");
                for value in call[open + 1..close].split(',').skip(1) {
                    instants.push(stamp(value.trim()));
                }
                rest = &rest[offset + close + 1..];
            }
            instants
        }
        other => panic!("unrecognized holiday kind in a module: {other}"),
    }
}

/// The families each venue's exported table intersects, as
/// `(venue evidence file, [(family, the family's own evidence file)])`.
///
/// This mirrors `holidays/venues.rs`'s routing table. The venue tests fence that
/// table against `hours_for_exchange`; this list exists so a venue's evidence can
/// be read against **its own** families' rows rather than against the whole
/// crate's holiday corpus. A family whose evidence file no longer resolves is a
/// failed lookup below, not a silently smaller set.
type VenueFamilies = (&'static str, &'static [(&'static str, &'static str)]);

const VENUE_FAMILIES: [VenueFamilies; 4] = [
    (
        "cme.md",
        &[
            ("globex_equity_index", "globex_equity_index.md"),
            ("globex_energy", "globex_energy.md"),
            ("globex_fx", "globex_fx.md"),
            ("globex_grains", "globex_grains.md"),
            ("globex_interest_rates", "globex_interest_rates.md"),
            ("globex_livestock", "globex_livestock.md"),
        ],
    ),
    (
        "cbot.md",
        &[
            ("globex_grains", "globex_grains.md"),
            ("globex_interest_rates", "globex_interest_rates.md"),
        ],
    ),
    ("comex.md", &[("globex_energy", "globex_energy.md")]),
    ("nymex.md", &[("globex_energy", "globex_energy.md")]),
];

/// Each venue's **profile clock** (AGENTS.md, LAW-HOLIDAY-SCOPE; the
/// 2026-10-09 amendment): the family whose table the venue's own table
/// mirrors verbatim. A venue row whose summary cell is byte-identical to its
/// clock family's row for the same trade date is the family's own summary,
/// carried verbatim, so the instant claims in it are the family file's claims
/// — fenced there by the row-level evidence fences — and the summary check
/// below does not re-judge them as venue claims.
const VENUE_CLOCKS: [(&str, &str); 4] = [
    ("cme.md", "globex_equity_index.md"),
    ("cbot.md", "globex_grains.md"),
    ("comex.md", "globex_energy.md"),
    ("nymex.md", "globex_energy.md"),
];

/// Splits a summary into the claims it makes and the evidence behind them.
///
/// A summary states its row, then the operator record behind it. The two are
/// separated by an em dash or by the first `eventDate`; a semicolon separates
/// two **claims** of the same row, so it is not a boundary. What follows the
/// boundary may name the family's ordinary grid — "the normal Thursday 17:00 CT"
/// — which is a fact about the week, not about this row.
fn summary_claims(summary: &str) -> &str {
    let mut end = summary.len();
    for marker in ["\u{2014}", "eventDate"] {
        if let Some(at) = summary.find(marker) {
            end = end.min(at);
        }
    }
    &summary[..end]
}

/// Every ISO date a summary names, with the row's own trade date first.
fn summary_days(summary: &str, own: &str) -> Vec<String> {
    let mut found = vec![own.to_owned()];
    let bytes = summary.as_bytes();
    let mut index = 0;
    while index + 10 <= bytes.len() {
        // A byte window that does not split a character: the summary carries
        // em dashes, so a fixed ten-byte slice can land inside one.
        let Some(window) = summary.get(index..index + 10) else {
            index += 1;
            continue;
        };
        let looks_like_a_day = window.as_bytes()[4] == b'-'
            && window.as_bytes()[7] == b'-'
            && window
                .chars()
                .enumerate()
                .all(|(at, character)| at == 4 || at == 7 || character.is_ascii_digit());
        if looks_like_a_day && Date::strptime("%Y-%m-%d", window).is_ok() {
            if !found.iter().any(|day| day == window) {
                found.push(window.to_owned());
            }
            index += 10;
        } else {
            index += 1;
        }
    }
    found
}

/// Every `hh:mm` or `hh:mm:ss` a text states, ignoring digits inside a longer number.
///
/// The window is taken with `get` and the halves with `get` as well, because the
/// prose carries em dashes: a fixed five-byte slice, or a `[3..]` split inside
/// it, can land mid-character and panic rather than simply not match.
fn stated_times(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index + 5 <= bytes.len() {
        let Some(window) = text.get(index..index + 5) else {
            index += 1;
            continue;
        };
        let looks_like_an_instant = window.as_bytes()[2] == b':'
            && window
                .get(..2)
                .is_some_and(|hour| hour.chars().all(|c| c.is_ascii_digit()))
            && window
                .get(3..)
                .is_some_and(|minute| minute.chars().all(|c| c.is_ascii_digit()));
        let bounded = index == 0 || !bytes[index - 1].is_ascii_digit();
        if looks_like_an_instant && bounded {
            let seconds = bytes
                .get(index + 5..index + 8)
                .filter(|suffix| suffix[0] == b':' && suffix[1..].iter().all(u8::is_ascii_digit));
            if seconds.is_some_and(|suffix| suffix != b":00") {
                found.push(text[index..index + 8].to_owned());
            } else {
                found.push(window.to_owned());
            }
            index += if seconds.is_some() { 8 } else { 5 };
        } else {
            index += 1;
        }
    }
    found
}

/// Every instant the given families' tables state, by trade date.
///
/// `families` are `(name, evidence file)` pairs: a block belongs to a family
/// when it declares that family's evidence file, which is how the family module
/// attributes its own rows. The venue module declares the venue's file instead,
/// so its `Unsourced` rows — which state no instant — cannot enter the set.
fn stated_instants_for(families: &[(&str, &str)]) -> BTreeMap<String, BTreeSet<String>> {
    let mut stated: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut resolved: BTreeSet<&str> = BTreeSet::new();
    for block in holiday_blocks() {
        let owned = families
            .iter()
            .filter(|(_, file)| block.files.iter().any(|declared| declared == file))
            .map(|(name, _)| *name)
            .collect::<Vec<_>>();
        if owned.is_empty() {
            continue;
        }
        resolved.extend(owned);
        for row in &block.rows {
            let entry = stated.entry(row.day.clone()).or_default();
            for instant in stated_instants(&row.kind, &block.module, &block.source) {
                entry.insert(instant);
            }
        }
    }
    for (name, _) in families {
        assert!(
            resolved.contains(name),
            "no holidays! block declares {name}'s evidence file, so this fence would \
             check the venue against a family it never read"
        );
    }
    stated
}

#[test]
fn every_instant_a_venue_summary_cites_is_one_its_families_state() {
    let files = evidence_files();
    for (file, families) in VENUE_FAMILIES {
        let text = files
            .get(file)
            .unwrap_or_else(|| panic!("{file} must exist in docs/evidence"));
        let stated = stated_instants_for(families);
        assert!(
            !stated.is_empty(),
            "{file}: the fence reads the family tables, so at least one must ship rows"
        );
        let holidays = section(text, "## Holidays")
            .unwrap_or_else(|| panic!("{file} must carry a `## Holidays` section"));
        let clock_text = files
            .get(
                VENUE_CLOCKS
                    .iter()
                    .find(|(venue, _)| *venue == file)
                    .map(|(_, clock)| *clock)
                    .expect("every venue here has a profile clock"),
            )
            .expect("the clock family's evidence file must exist");
        for line in holidays.lines().filter(|line| line.starts_with("| 2")) {
            let cells = line
                .trim_start_matches('|')
                .split('|')
                .map(str::trim)
                .collect::<Vec<_>>();
            if cells.len() < 6 {
                continue;
            }
            let (day, summary) = (cells[0], cells[5]);
            // A row the clock family also states verbatim is the family's own
            // summary, not a venue claim (the 2026-10-09 clock rule).
            if clock_text.lines().any(|family_line| {
                family_line.starts_with(&format!("| {day} |")) && family_line.contains(summary)
            }) {
                continue;
            }
            let named = summary_days(summary, day);
            let covered = named
                .iter()
                .filter_map(|named| stated.get(named))
                .collect::<Vec<_>>();
            if covered.is_empty() {
                continue;
            }
            for instant in stated_times(summary_claims(summary)) {
                assert!(
                    covered.iter().any(|set| set.contains(&instant)),
                    "{file}: the {day} row's summary states {instant} CT, but none of the \
                     families this venue routes states it on any covered date the summary \
                     names ({named:?}). Summary: {summary}"
                );
            }
        }
    }
}

/// A replacement row's printed instants are the block bounds it ships.
///
/// A `ReplacementBlocks` row states a **complete** trading day, so every
/// instant its evidence row quotes as printed is one of the row's own block
/// bounds. The citation fence checks the document id and the reverse fence
/// checks the trade date, but neither reads the instants: an evidence row whose
/// prose moved a single phase — the Sunday Pre-Open, say — while the module
/// kept the sourced one would pass both. This ties the printed cell to the
/// bounds the module declares — or imports from the family that declares them —
/// so prose that drifts from the data fails. The
/// other direction needs the family's own tests, because an instant can appear
/// in two blocks of the same day (16:00 CT is both the queue's open and the
/// following session's close), so membership alone cannot see the module move;
/// `the_published_sunday_pre_open_queues_are_fenced_at_their_bounds` probes the
/// phase through the public surface and does see it.
#[test]
fn a_replacement_rows_printed_instants_are_the_block_bounds_it_ships() {
    let files = evidence_files();
    let mut checked = 0_usize;

    for block in holiday_blocks() {
        for row in &block.rows {
            if !row.kind.starts_with("ReplacementBlocks(") {
                continue;
            }
            let stated = stated_instants(&row.kind, &block.module, &block.source)
                .into_iter()
                .collect::<BTreeSet<_>>();
            assert!(
                !stated.is_empty(),
                "{}: the {} replacement row states no instant at all",
                block.module,
                row.day
            );
            for name in &block.files {
                let text = files
                    .get(name)
                    .unwrap_or_else(|| panic!("{name} must exist in docs/evidence"));
                let holidays = section(text, "## Holidays")
                    .unwrap_or_else(|| panic!("{name} must carry a `## Holidays` section"));
                let line = holidays
                    .lines()
                    .find(|line| line.starts_with(&format!("| {} |", row.day)))
                    .unwrap_or_else(|| panic!("{name} records no {} holiday row", row.day));
                let printed = line
                    .trim_start_matches('|')
                    .split('|')
                    .nth(2)
                    .map(str::trim)
                    .expect("a holiday line carries a printed-instant cell");
                for instant in stated_times(printed) {
                    assert!(
                        stated.contains(&instant),
                        "{name}: the {} row prints {instant} CT, but the block bounds the \
                         module states on that trade date are {stated:?}. Printed cell: \
                         {printed}",
                        row.day
                    );
                }
                checked += 1;
            }
        }
    }

    assert!(
        checked > 0,
        "no replacement row was checked, so this fence is vacuous"
    );
}

/// A Saturday-session trade date whose Sunday legs a venue file also states must
/// cite the window that prints those legs.
///
/// `globex_energy`'s three replacement rows span two windows: the window cited
/// for the Saturday session stops there and prints **no** Sunday entry, and the
/// Sunday Pre-Open and Sunday-17:00-to-Monday-16:00 session come from the
/// window that starts on the Sunday. The family's own test fences its file; the
/// venue exports that repeat the row — `comex.md` and `nymex.md` — are read by
/// no other fence's documents, only by their instants, and an independent review
/// found both still quoting the Sunday pair against the Saturday-only window.
///
/// The table is keyed on the trade date and names the window that prints the
/// legs, so the fence is a lookup rather than a reading: a row that omits it, or
/// names a different one, fails here whatever the family's file says.
#[test]
fn a_venue_saturday_session_row_cites_the_window_that_prints_its_sunday_legs() {
    // (trade date, Saturday window, the window that actually prints the Sunday legs)
    const SUNDAY_LEG_WINDOWS: [(&str, &str, &str); 3] = [
        ("2026-06-22", "CME-SVC-2026-06-18", "CME-SVC-2026-06-21"),
        ("2026-07-06", "CME-SVC-2026-07-03", "CME-SVC-2026-07-03"),
        ("2027-06-21", "CME-SVC-2027-06-17", "CME-SVC-2027-06-20"),
    ];
    let files = evidence_files();
    for (file, _) in VENUE_FAMILIES {
        let text = files
            .get(file)
            .unwrap_or_else(|| panic!("{file} must exist in docs/evidence"));
        for (trade_date, saturday_window, sunday_window) in SUNDAY_LEG_WINDOWS {
            // Only a venue file that states the row is checked; a venue whose
            // intersection withholds the date ships no line for it.
            let Some(row) = text
                .lines()
                .find(|line| line.starts_with(&format!("| {trade_date} |")))
            else {
                continue;
            };
            // A venue whose routed families disagree states no instant, so its
            // `unsourced` row claims no event and cites no window for one.
            if row
                .split('|')
                .nth(2)
                .is_some_and(|kind| kind.trim() == "unsourced")
            {
                continue;
            }
            assert!(
                row.contains(&format!("`{saturday_window}`")),
                "{file}: the {trade_date} row must cite `{saturday_window}`, the window \
                 that carries its Saturday session"
            );
            assert!(
                row.contains(&format!("`{sunday_window}`")),
                "{file}: the {trade_date} row states the Sunday legs, so it must name \
                 `{sunday_window}`, the window that prints them: {row}"
            );
            for window in [saturday_window, sunday_window] {
                assert!(
                    text.contains(&format!("| `{window}` |")),
                    "{file}: {window} must be a recorded document, so the row's citation \
                     resolves: {trade_date}"
                );
            }
        }
    }
}

fn evidence_dir() -> PathBuf {
    repository_root().join(EVIDENCE_DIR)
}

/// Every evidence file, by file name.
fn evidence_files() -> BTreeMap<String, String> {
    fs::read_dir(evidence_dir())
        .expect("docs/evidence must exist")
        .map(|entry| {
            let path = entry.expect("evidence directory must be readable").path();
            let name = path
                .file_name()
                .expect("evidence file must have a name")
                .to_string_lossy()
                .into_owned();
            assert!(is_markdown(&name), "docs/evidence holds Markdown only");
            let text = fs::read_to_string(&path).expect("evidence file must be readable");
            (name, text)
        })
        .collect()
}

/// Returns a section's body, from its heading to the next `## ` heading.
fn section<'a>(text: &'a str, heading: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(&format!("\n{heading}"))?;
    Some(rest.split("\n## ").next().unwrap_or(rest))
}

/// The evidence file each ledger row links, by file name.
fn linked_evidence_files() -> Vec<(String, &'static str, &'static str)> {
    let exchange_names = exchange_rows()
        .into_iter()
        .map(wire_name)
        .collect::<BTreeSet<_>>();
    let mut linked = Vec::new();
    for row in exchange_rows() {
        linked.push((format!("{}.md", wire_name(row)), "`Exchange`", row));
    }
    for row in market_hours_key_rows() {
        let wire = wire_name(row);
        // A key that shares its wire name with an exchange takes the `_key`
        // suffix; no exchange wire name ends in `_key`, so it cannot collide.
        let suffix = if exchange_names.contains(wire) {
            "_key"
        } else {
            ""
        };
        linked.push((format!("{wire}{suffix}.md"), "`MarketHoursKey`", row));
    }
    linked
}

#[test]
fn every_revisions_block_declares_its_evidence_files() {
    let linked = linked_evidence_files()
        .into_iter()
        .map(|(name, _, _)| name)
        .collect::<BTreeSet<_>>();
    let blocks = revision_blocks();
    assert!(!blocks.is_empty(), "the crate must hold revision timelines");

    for block in blocks {
        assert!(
            !block.files.is_empty(),
            "revisions! block in {} declares no evidence file",
            block.module
        );
        for file in block.files {
            assert!(
                evidence_dir().join(&file).is_file(),
                "{} declares a missing evidence file: {file}",
                block.module
            );
            assert!(
                linked.contains(&file),
                "{} declares an evidence file no ledger row links: {file}",
                block.module
            );
        }
    }
}

#[test]
fn every_revision_row_day_appears_in_its_evidence_file() {
    let files = evidence_files();

    for block in revision_blocks() {
        for name in &block.files {
            let text = files.get(name).unwrap_or_else(|| {
                panic!("{} declares a missing evidence file: {name}", block.module)
            });
            let rows = section(text, "## Revision rows")
                .unwrap_or_else(|| panic!("{name} must carry a `## Revision rows` section"));
            for row in &block.rows {
                assert!(
                    rows.contains(&format!("- {} \u{2014}", row.day)),
                    "{name} does not record the {} revision row of {}",
                    row.day,
                    block.module
                );
            }
        }
    }
}

#[test]
fn every_evidence_revision_line_exists_in_source() {
    let mut by_file: BTreeMap<String, Vec<RevisionRow>> = BTreeMap::new();
    for block in revision_blocks() {
        for name in block.files {
            by_file.entry(name).or_default().extend(
                block
                    .rows
                    .iter()
                    .map(|row| RevisionRow {
                        day: row.day.clone(),
                        citation: row.citation.clone(),
                    })
                    .collect::<Vec<_>>(),
            );
        }
    }

    for (name, text) in evidence_files() {
        let rows = section(&text, "## Revision rows")
            .unwrap_or_else(|| panic!("{name} must carry a `## Revision rows` section"));
        let bullets = rows
            .lines()
            .filter(|line| line.starts_with("- "))
            .collect::<Vec<_>>();
        if bullets.is_empty() {
            assert!(
                rows.trim_start().starts_with("None."),
                "{name} lists no revision row and does not say why"
            );
            assert!(
                !by_file.contains_key(&name),
                "{name} says it has no revision row, but a revisions! block declares it"
            );
            continue;
        }
        for bullet in bullets {
            assert_revision_bullet(&name, bullet, by_file.get(&name));
        }
    }
}

/// Day-level boundaries an identity's `profile_at` selects on directly — the
/// `Date` and Unix-second constants in `eurex_profile_at`, `eex_profile_at`,
/// `b3.rs`, `bmv.rs`, `ice_endex.rs`, `ice_abu_dhabi.rs`, `binance.rs`,
/// `ice_canada.rs` and `coinbase_derivatives.rs` — never reach a `revisions!`
/// block, so every fence above is blind to them: a selector could move a date
/// with no evidence file recording it.
///
/// The handwritten cutover lists in
/// `tests/contract/session_invariants/historical_expectations.rs` do see them,
/// because they are compared against observable behaviour rather than generated
/// from the timelines. Require every date they record for an `Exchange` to
/// appear in that identity's evidence file, in its `## Revision rows` section
/// or in a `## Dated selectors` section beside it.
///
/// `HISTORICAL_INSTANT_CUTOVERS` records a UTC instant, and an evening boundary
/// belongs to the previous venue-local day (ICE Canada's 18:30 CT pre-open is
/// `2011-03-01 00:30 UTC`), so either day satisfies the fence for those rows.
///
/// Scope: both lists are keyed by `Exchange`, so a `MarketHoursKey` whose file
/// records the same shared selector — `eurex_key` against `eurex_profile_at`'s
/// 2018-12-10 boundary — is not reached here. Its `## Dated selectors` line is
/// kept for the reader; extending the cutover lists to keys is issue #86.
#[test]
fn every_handwritten_cutover_date_appears_in_its_evidence_file() {
    const DAY_LIST: &str = "HISTORICAL_CUTOVERS:";
    const INSTANT_LIST: &str = "HISTORICAL_INSTANT_CUTOVERS:";

    let path =
        repository_root().join("tests/contract/session_invariants/historical_expectations.rs");
    let source = fs::read_to_string(&path).expect("cutover expectations must be readable");
    let files = evidence_files();

    let wire_names = Exchange::ALL
        .iter()
        .map(|exchange| (format!("{exchange:?}"), exchange.as_str()))
        .collect::<BTreeMap<_, _>>();

    let mut checked = 0_usize;
    for (list, allow_previous_day) in [(DAY_LIST, false), (INSTANT_LIST, true)] {
        for (variant, day) in cutover_entries(&source, list) {
            let wire = wire_names
                .get(&variant)
                .unwrap_or_else(|| panic!("{list} names an unknown Exchange variant: {variant}"));
            let name = format!("{wire}.md");
            let text = files.get(&name).unwrap_or_else(|| {
                panic!("{list} names an identity with no evidence file: {name}")
            });

            let mut keyed = BTreeSet::new();
            for heading in ["## Revision rows", "## Dated selectors"] {
                let body = section(text, heading).unwrap_or_default();
                for bullet in body.lines().filter(|line| line.starts_with("- ")) {
                    keyed.extend(dated_bullet_key(&name, heading, bullet));
                }
            }

            let previous = day
                .yesterday()
                .expect("a cutover date must have a previous day")
                .strftime("%Y-%m-%d")
                .to_string();
            let day = day.strftime("%Y-%m-%d").to_string();

            assert!(
                keyed.contains(&day) || (allow_previous_day && keyed.contains(&previous)),
                "{name} keys no revision row or dated selector to the {day} cutover \
                 that {list} holds for {wire}; a date mentioned only in prose does not \
                 count — add a bullet under `## Revision rows` or `## Dated selectors` \
                 reading `- {day} \u{2014} T<n> \u{2014} <document id> \u{2014} <label>`"
            );
            checked = checked.saturating_add(1);
        }
    }

    assert!(
        checked > 100,
        "the cutover lists must parse; only {checked} entries were read"
    );
}

/// Returns the ISO day a dated bullet is keyed to, if it is one.
///
/// The grammar is the revision-row grammar `assert_revision_bullet` enforces:
/// `- YYYY-MM-DD — T<n> — <document id> — <label>`. A bullet that opens with an
/// ISO day must carry the rest of it, so a cutover cannot be satisfied by a
/// bullet that names a date without saying which document dates it; a bullet
/// that opens with anything else is ordinary prose and is skipped.
fn dated_bullet_key(name: &str, heading: &str, bullet: &str) -> Option<String> {
    let rest = bullet.trim_start_matches("- ");
    let day = rest.get(..10)?;
    let mut parts = day.split('-');
    let looks_dated = parts.clone().count() == 3
        && parts.all(|field| !field.is_empty() && field.chars().all(|c| c.is_ascii_digit()));
    if !looks_dated {
        return None;
    }
    assert!(
        Date::strptime("%Y-%m-%d", day).is_ok(),
        "{name}: a `{heading}` bullet opens with {day}, which is not a real calendar date: {bullet}"
    );

    let fields = rest.splitn(4, " \u{2014} ").collect::<Vec<_>>();
    assert_eq!(
        fields.len(),
        4,
        "{name}: a bullet under `{heading}` that opens with an ISO day must read \
         `- YYYY-MM-DD \u{2014} T<n> \u{2014} <document id> \u{2014} <label>`: {bullet}"
    );
    assert!(
        matches!(fields[1], "T1" | "T2" | "T3" | "T4"),
        "{name}: a dated bullet under `{heading}` must carry its own evidence tier: {bullet}"
    );
    assert!(
        !fields[2].trim().is_empty(),
        "{name}: a dated bullet under `{heading}` must name the document that dates it: {bullet}"
    );
    Some(day.to_owned())
}

/// Parses `(Exchange::Variant, (y, m, d), ..)` entries out of one cutover list.
fn cutover_entries(source: &str, list: &str) -> Vec<(String, Date)> {
    let start = source.find(list);
    assert!(start.is_some(), "cutover expectations must declare {list}");
    let start = start.expect("the list name was just asserted present");

    let opening = source[start..].find("= &[");
    assert!(opening.is_some(), "{list} must open a slice literal");
    let open = opening
        .expect("the slice literal was just asserted present")
        .saturating_add(start)
        .saturating_add(4);

    let mut depth = 1_usize;
    let mut end = open;
    for (offset, byte) in source[open..].bytes().enumerate() {
        match byte {
            b'[' => depth = depth.saturating_add(1),
            b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0 {
            end = open.saturating_add(offset);
            break;
        }
    }

    let mut entries = Vec::new();
    let mut rest = &source[open..end];
    while let Some(offset) = rest.find("Exchange::") {
        let after = &rest[offset.saturating_add("Exchange::".len())..];
        let variant = after
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>();
        let Some(tuple_start) = after.find('(') else {
            break;
        };
        let Some(tuple_end) = after[tuple_start..].find(')') else {
            break;
        };
        let numbers = after[tuple_start.saturating_add(1)..tuple_start.saturating_add(tuple_end)]
            .split(',')
            .filter_map(|field| field.trim().parse::<i32>().ok())
            .collect::<Vec<_>>();
        assert!(
            numbers.len() >= 3,
            "{list} entry for {variant} must open with (year, month, day)"
        );
        let date = date_opt(
            numbers[0],
            u32::try_from(numbers[1]).expect("month must be non-negative"),
            u32::try_from(numbers[2]).expect("day must be non-negative"),
        )
        .expect("every cutover entry must name a real calendar date");
        entries.push((variant, date));
        rest = &after[tuple_start.saturating_add(tuple_end)..];
    }
    entries
}

/// The two directional fences above test membership only, so counts can drift:
/// a file may repeat one evidence bullet, or carry one bullet for two timeline
/// rows that share a day, and both directions still pass. Compare multisets of
/// `(day, citation)` so the counts have to match as well.
///
/// Scope matches the reverse fence: a file no `revisions!` block declares has
/// no source multiset to compare against and is checked for grammar only
/// (issue #86).
///
/// Multiplicities add **within** one timeline and merge by maximum **across**
/// timelines that declare the same file. A seasonal twin — `eurex_fixed_income`
/// carries a CEST timeline and a CET one holding the identical two days — is
/// two encodings of one dated change, and LAW-EVIDENCE-FILES asks for one
/// bullet per change, not one per encoding.
#[test]
fn revision_rows_and_evidence_bullets_match_as_multisets() {
    let mut declared: BTreeMap<String, BTreeMap<(String, String), usize>> = BTreeMap::new();
    for block in revision_blocks() {
        let mut per_block: BTreeMap<(String, String), usize> = BTreeMap::new();
        for row in &block.rows {
            let slot = per_block
                .entry((row.day.clone(), row.citation.clone()))
                .or_default();
            *slot = slot.saturating_add(1);
        }
        for name in block.files {
            let counts = declared.entry(name).or_default();
            for (key, count) in &per_block {
                let slot = counts.entry(key.clone()).or_default();
                *slot = (*slot).max(*count);
            }
        }
    }

    let files = evidence_files();
    for (name, expected) in &declared {
        let text = files
            .get(name)
            .unwrap_or_else(|| panic!("missing evidence file: {name}"));
        let rows = section(text, "## Revision rows")
            .unwrap_or_else(|| panic!("{name} must carry a `## Revision rows` section"));

        let mut recorded: BTreeMap<(String, String), usize> = BTreeMap::new();
        for bullet in rows.lines().filter(|line| line.starts_with("- ")) {
            let fields = bullet
                .trim_start_matches("- ")
                .splitn(4, " \u{2014} ")
                .collect::<Vec<_>>();
            assert_eq!(
                fields.len(),
                4,
                "{name} revision line must read \
                 `- YYYY-MM-DD \u{2014} T<n> \u{2014} <id> \u{2014} <label>`: {bullet}"
            );
            let slot = recorded
                .entry((fields[0].to_owned(), fields[2].to_owned()))
                .or_default();
            *slot = slot.saturating_add(1);
        }

        assert_eq!(
            &recorded, expected,
            "{name}'s `## Revision rows` bullets must match its declaring timelines as a \
             multiset, one bullet per row: left is the evidence file, right is the source"
        );
    }
}

/// Asserts one `## Revision rows` bullet parses and matches its source tuple.
///
/// A module that encodes its dated cutovers as `Date` constants rather
/// than `revisions!` tuples (`vienna.rs`, `europe.rs`, `binance.rs` and the
/// ICE siblings) declares no block, so its bullets are checked for grammar
/// only; extending the day fence to those boundaries is issue #86.
fn assert_revision_bullet(name: &str, bullet: &str, source: Option<&Vec<RevisionRow>>) {
    let fields = bullet
        .trim_start_matches("- ")
        .splitn(4, " \u{2014} ")
        .collect::<Vec<_>>();
    assert_eq!(
        fields.len(),
        4,
        "{name} revision line must read `- YYYY-MM-DD \u{2014} T<n> \u{2014} <id> \u{2014} <label>`: {bullet}"
    );
    let (day, tier, id) = (fields[0], fields[1], fields[2]);
    assert!(
        day.len() == 10 && day.split('-').count() == 3,
        "{name} revision line must open with an ISO day: {bullet}"
    );
    assert!(
        matches!(tier, "T1" | "T2" | "T3" | "T4"),
        "{name} revision line must carry that row's own evidence tier: {bullet}"
    );
    assert!(
        !fields[3].trim().is_empty(),
        "{name} revision line must carry a label: {bullet}"
    );
    let Some(rows) = source else {
        return;
    };
    let matching = rows.iter().filter(|row| row.day == day).collect::<Vec<_>>();
    assert!(
        !matching.is_empty(),
        "{name} records a revision row no declaring timeline holds: {bullet}"
    );
    assert!(
        matching.iter().any(|row| row.citation == id),
        "{name}'s citation for {day} is not the timeline's literal: {bullet}"
    );
}

#[test]
fn every_ledger_row_links_an_existing_evidence_file() {
    for (expected, _, row) in linked_evidence_files() {
        assert_eq!(
            evidence_target(row),
            expected,
            "ledger row must link its own evidence file: {row}"
        );
        assert!(
            evidence_dir().join(&expected).is_file(),
            "ledger row links a missing evidence file: {expected}"
        );
    }
}

#[test]
fn every_evidence_file_is_linked_by_exactly_one_row() {
    let mut linked: BTreeMap<String, usize> = BTreeMap::new();
    for (name, _, _) in linked_evidence_files() {
        *linked.entry(name).or_default() += 1;
    }
    for (name, count) in &linked {
        assert_eq!(*count, 1, "{name} is linked by {count} ledger rows");
    }

    let present = evidence_files().into_keys().collect::<BTreeSet<_>>();
    let expected = linked.into_keys().collect::<BTreeSet<_>>();
    assert_eq!(
        present, expected,
        "docs/evidence and the ledger's evidence links must be a bijection"
    );
}

#[test]
fn every_evidence_file_has_the_required_sections() {
    for (name, text) in evidence_files() {
        let mut lines = text.lines();
        assert_eq!(
            lines.next(),
            Some("<!-- SPDX-License-Identifier: MIT-0 -->"),
            "{name} must open with the SPDX header"
        );
        assert!(
            text.contains("\n# `"),
            "{name} must title itself with its identity"
        );
        let mut position = 0_usize;
        for heading in REQUIRED_SECTIONS {
            let found = text
                .find(&format!("\n{heading}"))
                .unwrap_or_else(|| panic!("{name} is missing the section `{heading}`"));
            assert!(
                found > position,
                "{name} carries its sections out of order at `{heading}`"
            );
            position = found;
        }
    }
}

#[test]
fn every_evidence_file_names_its_ledger_row() {
    let files = evidence_files();
    for (name, kind, _) in linked_evidence_files() {
        let text = files
            .get(&name)
            .unwrap_or_else(|| panic!("missing evidence file: {name}"));
        assert!(
            text.contains(&format!("- **Kind:** {kind}")),
            "{name} must declare the surface its ledger row sits on: {kind}"
        );
    }
}

#[test]
fn modules_carry_no_narrative() {
    let debt = NARRATIVE_DEBT.iter().copied().collect::<BTreeSet<_>>();
    let mut migrated = 0_usize;

    for path in schedule_sources() {
        let module = relative(&path);
        let text = fs::read_to_string(&path).expect("schedule module must be readable");
        let longest = longest_comment_run(&text);
        if debt.contains(module.as_str()) {
            assert!(
                longest > MAX_COMMENT_RUN,
                "{module} carries no narrative any more; remove it from NARRATIVE_DEBT"
            );
            continue;
        }
        migrated = migrated.saturating_add(1);
        assert!(
            longest <= MAX_COMMENT_RUN,
            "LAW-EVIDENCE-FILES: {module} carries a {longest}-line comment run; \
             narrative belongs in its evidence file"
        );
    }

    assert!(migrated > 0, "the schedule tree must hold migrated modules");
}

/// Returns the longest run of plain `//` lines in a module.
fn longest_comment_run(text: &str) -> usize {
    let mut longest = 0_usize;
    let mut run = 0_usize;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("///") || trimmed.starts_with("//!") {
            run = 0;
        } else if trimmed.starts_with("//") {
            run = run.saturating_add(1);
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    longest
}

/// One dated cutover encoded as a `Date` constant outside a `revisions!`
/// block (issue #86).
struct DatedConstant {
    /// Repository-relative source file that declares it.
    module: String,
    /// The constant's own name, as the source writes it.
    name: String,
    /// The cutover day it states, as `YYYY-MM-DD`.
    day: String,
}

/// Returns every `const NAME: Date = effective_date(y, m, d);` in `src/`.
///
/// A module that encodes a dated cutover this way declares no `revisions!`
/// block, so `every_revision_row_day_appears_in_its_evidence_file` cannot see
/// its day and nothing proves the source and the evidence agree. This is the
/// second source of dated boundaries that fence needs (issue #86).
///
/// Only the `effective_date(y, m, d)` form is collected here. The cutover
/// instants encoded as raw `i64` Unix-second constants state no day literal to
/// read, so they are attributed the other way: each carries a
/// `// Dated boundary <day>: docs/evidence/<file>.md` declaration beside the
/// constant, which [`declared_dated_boundaries`] collects and
/// [`every_declared_dated_boundary_day_appears_in_its_evidence_file`] checks.
/// Together the two fences attribute every dated boundary in the crate
/// (issue #86).
fn dated_constants() -> Vec<DatedConstant> {
    let mut found = Vec::new();
    for path in crate_sources() {
        let text = fs::read_to_string(&path).expect("source file must be readable");
        let module = relative(&path);
        for line in text.lines() {
            let trimmed = line.trim();
            // `pub const` is admitted as well as a private `const`, and the type
            // may be written either bare or fully qualified: both spellings ship
            // cutovers, and an earlier version of this matcher collected only the
            // bare private form, which left twelve of the sixteen constants
            // unfenced. [`SUPPORT_FLOOR`] is excluded by name — it is the crate's
            // own support boundary rather than an exchange cutover, and it is not
            // a date the crate may revise.
            let Some(rest) = trimmed
                .strip_prefix("pub const ")
                .or_else(|| trimmed.strip_prefix("const "))
            else {
                continue;
            };
            let Some((name, value)) = rest
                .split_once(": Date = ")
                .or_else(|| rest.split_once(": jiff::civil::Date = "))
            else {
                continue;
            };
            let name = name.trim();
            if name == "SUPPORT_FLOOR" {
                continue;
            }
            let Some(args) = value
                .trim_end_matches(';')
                .strip_prefix("effective_date(")
                .and_then(|inner| inner.strip_suffix(')'))
            else {
                continue;
            };
            let parts = args.split(',').map(str::trim).collect::<Vec<_>>();
            let [year, month, day] = parts.as_slice() else {
                continue;
            };
            found.push(DatedConstant {
                module: module.clone(),
                name: name.to_owned(),
                day: format!(
                    "{:0>4}-{:0>2}-{:0>2}",
                    year.parse::<i32>().expect("a year literal"),
                    month.parse::<u32>().expect("a month literal"),
                    day.parse::<u32>().expect("a day literal"),
                ),
            });
        }
    }
    found
}

/// The evidence files one module's dated constants are recorded in.
///
/// A module without an `// Evidence:` declaration falls back to the convention
/// that its own file name is its evidence file, which is how the single-family
/// modules are laid out; `vienna` is the shipped exception, its three era
/// boundaries being written up in `vienna.md`.
fn evidence_files_for_dated_constants(
    module: &str,
    files: &BTreeMap<String, String>,
) -> Vec<String> {
    let stem = module
        .rsplit('/')
        .next()
        .and_then(|name| name.strip_suffix(".rs"))
        .expect("a Rust source file ends in .rs");
    let conventional = format!("{stem}.md");
    if files.contains_key(&conventional) {
        return vec![conventional];
    }
    match stem {
        "vienna" => vec!["vienna.md".to_owned(), "vienna_equities.md".to_owned()],
        // `oanda_asia.rs` carries two owners' era bounds: the China A50 and
        // Singapore 30 books.
        "oanda_asia" => vec![
            "oanda_china50_cfd.md".to_owned(),
            "oanda_singapore30_cfd.md".to_owned(),
        ],
        // `europe.rs` carries two owners' cutovers: Eurex's Asian-hours change and
        // EEX's Nordic Zonal Power launch.
        "europe" => vec!["eurex.md".to_owned(), "eex.md".to_owned()],
        // A module the map does not know is reported by the fence rather than
        // panicking here, so one run lists every module whose constants are
        // unfenced instead of stopping at the first.
        _ => Vec::new(),
    }
}

#[test]
fn every_dated_constant_day_appears_in_its_evidence_file() {
    let files = evidence_files();
    let constants = dated_constants();
    assert!(
        !constants.is_empty(),
        "the fence must find at least the shipped dated constants; a matcher that \
         matches nothing would pass vacuously"
    );

    // Collect every violation before failing, so one run tells a reader the whole
    // list rather than only the first module that is behind.
    let mut unfenced = Vec::new();
    for constant in &constants {
        let candidates = evidence_files_for_dated_constants(&constant.module, &files);
        if candidates.is_empty() {
            unfenced.push(format!(
                "{}: `const {}` = {} (no evidence file is mapped for this module)",
                constant.module, constant.name, constant.day
            ));
            continue;
        }
        // A dated constant is recorded in whichever of the two sections the
        // owning evidence file uses: a `revisions!`-backed identity lists it under
        // `## Revision rows`, while a module that selects on a bare constant
        // records it under `## Dated selectors` in the same bullet grammar. Only
        // looking in the first section is what left twelve shipped constants
        // reported as unfenced when their rows were already written.
        let recorded = candidates.iter().any(|name| {
            files.get(name).is_some_and(|text| {
                ["## Revision rows", "## Dated selectors"]
                    .iter()
                    .any(|heading| {
                        section(text, heading).is_some_and(|rows| {
                            rows.contains(&format!("- {} \u{2014}", constant.day))
                        })
                    })
            })
        });
        if !recorded {
            unfenced.push(format!(
                "{}: `const {}` = {} (checked {candidates:?})",
                constant.module, constant.name, constant.day
            ));
        }
    }
    assert!(
        unfenced.is_empty(),
        "{} dated constant(s) carry no `## Revision rows` line in their evidence file:\n  {}",
        unfenced.len(),
        unfenced.join("\n  ")
    );
}

#[test]
fn the_dated_constant_fence_reads_every_shipped_constant() {
    // A guard on the fence itself. The collection is pinned **by count** as well
    // as by example, because the failure this fence had was silent under-collection:
    // it matched only bare private `Date` constants and so saw 3 of the 15
    // shipped ones, reporting green while twelve cutovers were unfenced. Naming
    // examples alone would not have caught that, so every module that ships a
    // dated constant is required to contribute at least one, and the total is
    // pinned to the number the crate ships today.
    let constants = dated_constants();
    let days = constants.iter().map(|c| c.day.as_str()).collect::<Vec<_>>();

    // One bare-private const per spelling the matcher must handle.
    for day in ["2017-07-31", "2019-05-02", "2020-12-01"] {
        assert!(
            days.contains(&day),
            "the Vienna era boundary {day} must be collected by the fence"
        );
    }
    // And one `jiff::civil::Date`-qualified const, the spelling the first
    // matcher missed entirely.
    for day in ["2018-12-10", "2024-03-25", "2013-10-07", "2026-04-13"] {
        assert!(
            days.contains(&day),
            "the qualified-type cutover {day} must be collected by the fence"
        );
    }

    let modules = constants
        .iter()
        .map(|c| c.module.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        constants.len(),
        23,
        "the fence collects every dated constant the crate ships; found {} in {modules:?}. \
         A drop means the matcher stopped seeing a spelling, not that a constant was removed",
        constants.len()
    );
}

/// One dated boundary declared beside an instant constant, in the shape the
/// `// Evidence:` line established (issue #86).
struct DatedBoundary {
    /// Repository-relative source file that declares it.
    module: String,
    /// The boundary day the evidence records, as `YYYY-MM-DD`.
    day: String,
    /// The evidence file the declaration names.
    file: String,
}

/// Returns every `// Dated boundary <day>: docs/evidence/<file>.md` line in
/// `src/`.
///
/// A cutover encoded as a raw `i64` Unix-instant constant states an exact
/// instant whose day is a derivation, not a literal, so the scanner cannot
/// derive the day the evidence records — a venue-civil day and the instant's
/// own UTC day can disagree, and ICE Canada's 2011 boundary is the shipped
/// case (18:30 CT on the 2011-02-28 civil day is 2011-03-01 in UTC). The
/// declaration states the day beside the constant instead, in the same shape
/// as the `// Evidence:` line, and this scanner collects it. The effective
///-date constants the [`dated_constants`] matcher reads need no declaration;
/// the two fences together attribute every dated boundary in the crate.
fn declared_dated_boundaries() -> Vec<DatedBoundary> {
    const MARKER: &str = "// Dated boundary ";
    let mut found = Vec::new();
    for path in crate_sources() {
        let text = fs::read_to_string(&path).expect("source file must be readable");
        let module = relative(&path);
        for line in text.lines() {
            let trimmed = line.trim();
            let Some(rest) = trimmed.strip_prefix(MARKER) else {
                continue;
            };
            let (day, file) = rest.split_once(": ").unwrap_or_else(|| {
                panic!(
                    "{module}: a `// Dated boundary` line reads \
                     `// Dated boundary YYYY-MM-DD: docs/evidence/<file>.md`: {trimmed}"
                )
            });
            assert!(
                Date::strptime("%Y-%m-%d", day).is_ok(),
                "{module}: a dated-boundary day must be an ISO calendar day: {trimmed}"
            );
            let file = file.strip_prefix("docs/evidence/").unwrap_or_else(|| {
                panic!("{module}: a dated boundary names its evidence file under docs/evidence/: {trimmed}")
            });
            assert!(
                is_markdown(file) && !file.contains('/'),
                "{module}: a dated boundary names one Markdown evidence file: {trimmed}"
            );
            found.push(DatedBoundary {
                module: module.clone(),
                day: day.to_owned(),
                file: file.to_owned(),
            });
        }
    }
    found
}

#[test]
fn every_declared_dated_boundary_day_appears_in_its_evidence_file() {
    let files = evidence_files();
    let boundaries = declared_dated_boundaries();

    // Collect every violation before failing, so one run lists the whole set.
    let mut unfenced = Vec::new();
    for boundary in &boundaries {
        let Some(text) = files.get(&boundary.file) else {
            unfenced.push(format!(
                "{}: boundary {} names a missing evidence file {}",
                boundary.module, boundary.day, boundary.file
            ));
            continue;
        };
        // The day sits in whichever section the owning file records selectors
        // in, exactly as [`every_dated_constant_day_appears_in_its_evidence_file`]
        // reads the date constants.
        let recorded = ["## Dated selectors", "## Revision rows"]
            .iter()
            .any(|heading| {
                section(text, heading)
                    .is_some_and(|rows| rows.contains(&format!("- {} \u{2014}", boundary.day)))
            });
        if !recorded {
            unfenced.push(format!(
                "{}: boundary {} is not recorded in {}",
                boundary.module, boundary.day, boundary.file
            ));
        }
    }
    assert!(
        unfenced.is_empty(),
        "{} declared dated boundary(ies) carry no `- <day> \u{2014}` line in their \
         evidence file's `## Dated selectors` or `## Revision rows` section:\n  {}",
        unfenced.len(),
        unfenced.join("\n  ")
    );
}

#[test]
fn the_dated_boundary_fence_reads_every_shipped_instant_constant() {
    // The guard on the declaration fence, matching the dated-constant fence's
    // own: every module that encodes a cutover as a Unix-instant constant
    // contributes at least one declaration, and the total is pinned to the
    // number the crate ships today, so a deleted declaration fails here
    // instead of silently unattributing a boundary.
    let boundaries = declared_dated_boundaries();
    let days = boundaries
        .iter()
        .map(|b| b.day.as_str())
        .collect::<Vec<_>>();
    for day in [
        "2021-06-28",
        "2011-02-28",
        "2019-09-13",
        "2019-09-14",
        "2026-12-06",
    ] {
        assert!(
            days.contains(&day),
            "the instant-constant boundary {day} must be declared beside its constant"
        );
    }
    assert_eq!(
        boundaries.len(),
        12,
        "the fence reads every declared dated boundary the crate ships; found {}. \
         A drop means a declaration was removed, not that a boundary was",
        boundaries.len()
    );
}
