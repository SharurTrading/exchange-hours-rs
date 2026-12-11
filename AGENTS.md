<!-- SPDX-License-Identifier: MIT-0 -->

# AGENTS.md — the charter, for humans and coding agents

This file states what the crate is for, the named laws that code comments and
ledger rows cite, and the rules any change to this repository must follow. It
was rewritten on 2026-09-12 (UTC) after an architectural review
(`docs/plans/2026-09-12-architectural-review.md`); law names were kept wherever
a law's intent survived so that existing citations stay valid. The 2026-09-21
(UTC) amendment adopted a permanent 2025 floor and complete served-scope
coverage, staged in [the release
plan](docs/plans/2026-09-12-path-to-release.md). The 2026-09-27 (UTC) amendment
reverses the floor decision: the support floor returns to **2010-01-01**, the
pre-2025 history the crate ships is retained rather than removed (Stage 5's
removal programme is cancelled; #117 closed and reverted by #185), and the
2010–2024 era's known gaps (#110, #101, #112, #89) close before 1.0.0 instead of
being deleted past. The 2026-09-30 (UTC) refresh records that the coverage
contract is enforced, not pending: the migration status and LAW-COVERAGE now
describe what ships (closes #154). The 2026-10-05 (UTC) amendment names
`SharurTrading/exchange-hours-evidence` as the research store's public home — a
byte-identical, PR-gated mirror the evidence-audit workflow checks out for the
Documents-digest fence, and the checkout `cargo xtask verify-evidence` resolves
(#288). The 2026-10-06 (UTC) amendment generalizes the sourced-intersection rule
from undated changeovers to whole evidence spans between sourced windows: the
bridged residual (`CoverageGapReason::HolidayWindowsBridged`, issue #296) and
the refusal context that travels beside a typed refusal. The 2026-10-07 (UTC)
amendment extends the bridge to one-flank spans **below the first audited
window** — sessions answer there, holiday classification refuses typed — while
spans above the last window stay the publication horizon's to govern. The
2026-10-09 (UTC) amendment completes the venue profile-clock rule (#153, #242):
each CME venue's holiday table is the verbatim mirror of its clock family's
table, so a routed family's dissent is recorded beside the served answer instead
of withholding the venue's date, and the globex futures families' remaining
not-worked-up markers (the three Juneteenth dates, and Presidents' Day and Good
Friday 2023 for five families) closed as data. The 2026-10-31 (UTC) amendment
adds `ExchangeCalendar::with_last_known_week`: a caller may explicitly select the
weekly profile an identity knows wherever a default calendar would refuse at or
above the floor, and `ExchangeCalendar::with_next_known_week` the next week it knows
before its coverage, while a default calendar's answers and refusals are unchanged. The law
names are unchanged.

## Migration status — 2026-09-30 UTC

The 2010 contract below **ships**. Identity-backed date-aware queries enforce
LAW-COVERAGE (#115): `ExchangeCalendar::trade_date`, `session_bounds`,
`is_accepting_orders`, `is_order_entry_only`, `session_state`,
`is_maintenance`, `is_closed_trade_date`, the `candle_*` adapters and
`next_session_*` all return `Result<_, CalendarQueryError>`, with
`BeforeSupportFloor`, `OutsideCoveredRange`, `UnresolvedGap` and
`SearchExhausted` all reachable — an unknown date is never reported as a
market closure or an ordinary one. The support floor is 2010-01-01, the
restored 2010–2024 audited windows answer again, and the pre-2025 known gaps
surface as explicit coverage verdicts rather than being removed: the #110
livestock-era encoding gap and the #101 2010–2012 interest-rate holiday grid
closed as data on main (#187 and #189), and the #112 Coinbase source defects
and the #89 pre-2025 quotations close as data before 1.0.0. The ledger
records what actually ships.

What still does not enforce the contract: `hours_at`, `hours_for_*` and
`session_profile` are static-table accessors that check normal-week coverage
only, and detached caller-supplied `MarketHours` snapshots keep their
no-holiday contract — the caller's `DayPolicy` overlay is the only layer
there. Built-in replacement-session data ships as `HolidayKind::ReplacementBlocks`
rows in eight family tables through the `ExceptionBlock` engine (#93).
Complete served data (#116) and the remaining stages land in separate reviewed
changes before the release gate (#119) is satisfied; do not implement those
stages as incidental cleanup in a documentation change.

## Purpose

`exchange-hours` is the live session calendar for the instruments its consumer
can route. Its consumer is SharurPlatform, which will support more markets over
time. For every served instrument's exact family or documented venue scope,
the target is complete coverage from the permanent **1 January 2010** floor
(or its later sourced launch) through the operator's sufficiently specified,
unconditional publications. Each later year stays in the supported history.
Within that coverage the crate answers five questions: is the market open now;
where does this trading day begin and end; which trade date does an instant
belong to; when does the next session open; is this gap a closure. Complete
coverage includes normal-week changes, required phases and every holiday or
special-session arrangement in LAW-HOLIDAY-SCOPE. Unsupported coverage must be
an explicit error, never a claim that a market is open or closed.
It is not an archive of exchange history for its own sake and it is not a public
reference work; every rule below is judged against those five questions and
the cost of keeping them true.

## Current OANDA release scope — 2026-10-12 UTC

For the 1.1.0 OANDA activation, the maintainer prioritizes verified current
operation and sufficiently specified published future arrangements. The
historical research still missing for this activation is consolidated in
[#332](https://github.com/SharurTrading/exchange-hours-rs/issues/332); it does
not block this release or activation under LAW-SERVICE-TIERS,
LAW-HOLIDAY-SCOPE and LAW-BOUNDED-WORK. This is a release-scope exception,
not a complete-history claim or a change to the permanent 2010-01-01 floor.
It applies to the nine reached OANDA book keys, the seven newly reached
cash-equity scopes recorded in the ledger's 2026-10-12 activation note, and
the three already admitted OANDA donor keys `eurex`, `eurex_fixed_income`
and `ice_us_sugar`. Their earlier incomplete spans also remain disclosed
in #332; admission never improves their evidence or actual coverage.

Keep their actual sourced horizons, audited holiday windows, `Partial`
labels and typed coverage behavior. Unaudited history remains unaudited;
the existing sourced-intersection bridge may answer session questions while
holiday classification refuses. No capture date becomes an exchange
cutover. Current source or implementation defects still block release.
The OANDA UK FX, TRY, US commodity CFD, spot-metal and US index CFD
holiday audit extends through 2027-01-26. The
US Treasury CFD audit extends through 2026-12-23. The other OANDA books
retain their 2026-10-30 horizon;
unpublished later dates and insufficiently specified future exceptions
remain typed refusals, never inferred ordinary trading. Extending an
operator publication requires source review before claiming the added dates.

The maintainer's chosen inheritance from an equivalent calendar selected
by product timezone is caller policy, disclosed as user customization.
Explicit OANDA exceptions take precedence. This assumption does not improve
the library's operator evidence or completeness verdict. Independent review,
source digests, exact-head verification, consumer checks, monthly monitoring
for these holiday-bearing served scopes and tagged-release pinning remain
required. Historical completion remains the target tracked in #332.

## Laws

- **LAW-DETERMINISM** — library code never reads a clock, performs I/O, or uses
  randomness. Same inputs, same answer, forever. Enforced structurally where
  possible. Jiff is built with `default-features = false`. A calendar uses
  embedded zones by default. A caller may supply one immutable, versioned
  snapshot for all venue and reference zones in a run. Live trading and
  backtests use the compiled zones by default. Repository tooling checks
  IANA for new releases during CI.
  The calendar crate's lint configuration disallows time reads and ambient
  database lookups when dependency feature unification makes them available.
- **LAW-PANIC** — production queries are total: they do not panic, hang, or use
  unreachable fallbacks. Caller-created and deserialized `SessionRule` values
  must pass the same weekday and local-boundary checks on input. Absence and
  bounded-search exhaustion are explicit.
- **LAW-INVARIANT** — A supposedly impossible branch is not permission
  to invent a business value or silently abandon work. Exhaustive
  matches, failed conversions and missing required state must not
  fabricate a side, price, quantity, identity, account mode or success
  merely to satisfy the type checker or avoid a panic. Prefer a type or
  function boundary that makes the invalid combination unrepresentable;
  where it remains representable, report a typed invariant failure to
  the owning caller. A bare `return`, `continue`, `None`, `Ok(())`,
  log-only path or `Default` is not a fix when it disguises that failure
  as absence, success or a benign no-op. Legitimate optional values,
  declared defaults and duplicate/stale outcomes remain valid only when
  they express the operation's actual contract. An "unreachable by
  construction" comment or `debug_assert!` alone does not establish a
  release-build outcome. Review verifies the caller handles the failure
  explicitly, preserves accepted evidence and avoids partial
  business-state mutation. Test a representable failure at its owning
  boundary and assert its observable outcome and state preservation, not
  merely that it does not panic. Existing violations found outside the
  current change receive a tracked issue with the path and required
  outcome.
- **STYLE-LOG** — library code emits no output. Diagnostics belong to callers;
  tests may print only when it makes a failure reproducible.
- **TEST-LAYOUT** — every test is an integration test over the public surface.
  Tests get nothing callers do not also get: no `#[cfg(test)]` back doors, no
  test-only methods on production types, no `pub(crate)` leaks for test access.
- **LAW-SERVICE-TIERS** — every `Exchange` and `MarketHoursKey` is either
  **served** or **dormant**, and the ledger says which. An identity is served
  when a consumer instrument can reach it: a root in the consumer's family map
  points at the key, or the consumer's adapters admit the venue. Everything
  else is dormant: kept, correct as of its last review, never deleted, and
  re-reviewed only when a consumer reaches it or the maintainer names it as a
  planned market. The obligations differ by tier and are stated in the table
  below. A new identity is admitted when a consumer can reach it or the
  maintainer names the market it is planned for; a shape no consumer can route
  is not modelled, however well it could be sourced. Trade-type variants of a
  family (TAS, TAM, BTIC, TACO, TMAC) are the worked example: the consumer maps
  a variant to its underlying family with a disclosed variant flag, and a
  variant earns its own key only when a consumer maps one. Research already
  done for an unbuilt key is kept in the research store, not discarded.

  | Obligation | Served | Dormant |
  |---|---|---|
  | Current schedule sourced at T1 or T2 | required | required at last review |
  | Dated history from the permanent 2010 floor | complete for each served instrument scope | labelled coverage; complete before activation |
  | All holiday and special-session data | complete, floor to sufficiently specified published future | on demand; complete before activation |
  | Review cadence (LAW-WATCH) | monthly if high-churn, 24/7 or holiday-bearing, else quarterly | on demand |
  | Follow-ups tracked as issues | required | recorded in the evidence file |

  A broad venue intersection is not a substitute for an instrument's exact
  calendar. Its disagreement dates remain explicitly partial and do not block
  release when every reachable instrument has complete family/scope coverage.
  Dormant completeness does not block release. A dormant identity's runtime
  pruning still belongs to #117; its wire identity and archived evidence stay.

- **LAW-COVERAGE** — the support floor is fixed at 2010-01-01 (the 2026-09-27
  amendment moved it back from the 2026-09-21 decision's 2025-01-01), never a
  rolling previous-year window. Complete coverage means no unresolved normal-week,
  required-phase, holiday or special-session gap in the claimed interval. An
  audited window containing `Unsourced` dates is not complete. Identity-backed
  date-aware queries return explicit coverage errors before the support floor,
  outside covered ranges, within unresolved gaps, or when a result requires an
  unknown date during a bounded search. A known closure, absent session and
  search exhaustion remain distinct from missing evidence. Normal-week
  snapshots retain their no-holiday contract, and detached caller-supplied
  `MarketHours` snapshots remain exactly their supplied rules.
  `ExchangeCalendar::with_last_known_week` is a caller's explicit selection of
  the weekly profile an identity knows wherever a default calendar would refuse
  at or above the floor, and `with_next_known_week` of the next week it knows before
  its coverage; neither changes an answer of the default calendar, and their answers
  there are reported as `NormalWeekOnly`, never as evidence. The
  identity-backed date-aware surface enforces this contract (#115); the
  static-table accessors (`hours_at`, `hours_for_*`, `session_profile`) and
  detached snapshots do not, as the migration status records.
- **LAW-PRIMARY-SOURCES** — every session time, every dated change and every
  holiday in this crate is backed by evidence at a recorded **tier**:
  - **T1**, the operator's own statement — rulebook, notice, circular,
    specification page, product change log, holiday calendar — read from the
    operator or from a verbatim public mirror of the operator's document.
  - **T2**, the operator's own machine channel — a session-schedule feed, a
    trading-hours service, a reference-data API — read as bytes and saved.
  - **T3**, a restatement by a member firm, vendor, data provider or index
    publisher.
  - **T4**, press and everything else.

  A current schedule needs T1 or T2. A dated change needs an unconditional day
  stated by the operator: at T1 in session language, or at T2 when the feed
  carries the operator's own trade dates on both sides of the boundary. T3 may
  date a change only when it mirrors an operator document verbatim, and T3 may
  corroborate; T4 never keys a row and is recorded only as residual risk. A
  venue feed's labelled close or halt event is session language unless the
  operator's prose contradicts it; an open-and-close pair that no operator prose
  mentions is not. A conditional launch clause on a day now past is discharged
  when a later operator artifact witnesses the new state, and the discharge is
  recorded beside the row. An operator's own dated change log is T1 when the
  entry is the operator's, the day is stated inside that entry or a header that
  scopes it, it is in session language, and the log is calibrated against a
  change the crate already holds from another T1 document; a bare day-and-month
  means the occurrence nearest the entry's issue date. When two operator
  statements conflict, establish their lineage first (a page's version history,
  a document's own date, whether one merely reprints the other); serve what
  both state and withhold only what they dispute, and record both. A row's tier
  and document id live beside the row (LAW-EVIDENCE-FILES). A venue that merely
  coincides with another still gets its own named profile.
- **LAW-PUBLIC-SOURCES** — public sources are preferred and are the only ones
  a reader can re-verify, so cite them wherever they exist. A source behind
  authentication is admissible only as **T2**, only when it is the operator's
  own channel, and only when the retrieved artifact is saved in the research
  store with its retrieval date and quoted in the evidence file. A document on
  a member portal is admissible as T1 through a verbatim public mirror; the
  portal's index entry alone proves that a document exists and when it was
  published, not what it says.
- **LAW-NO-FABRICATED-DATES** — a historical cutover exists only when the
  evidence states an **unconditional, day-level** effective date at the tier
  LAW-PRIMARY-SOURCES requires. A real change without one is documented as a
  known gap, never given an invented date. A future date contingent on a
  readiness filing, regulatory condition, or infrastructure rollout stays in
  the watch list and out of runtime selectors. An unconditional, fully sourced
  future date **may** be encoded ahead of its effective day, so instant-driven
  queries roll over with no release in between; the row's review date is the
  UTC date the evidence was checked (LAW-UTC-DATES), and a slipped or cancelled
  change is corrected as a schedule fix. Day-level revision rows are keyed to
  the local **opening day** of the first session they govern, and a day-level
  revision boundary never splits a running session; a sourced change whose
  boundary falls at a stated intraday instant is an exact-instant cutover,
  never a day-level row rounded to local midnight. Amendment history is
  maintained from **January 2010**. Earlier documents may prove the baseline
  and the context needed for complete sessions crossing the support boundary;
  the boundary itself is not an exchange cutover and never earns a revision row.
- **LAW-UTC-DATES** — every date the repository records about its own work is
  the UTC calendar date on which that work happened: a ledger `Reviewed on`, a
  knowledge-bound row's date and citation label, an audit or ledger amendment
  note, a CHANGELOG release date. Never use the author's local date or the
  commit's timezone offset. The crate is UTC in, UTC out, and its records keep
  the same clock, so a date never depends on where a maintainer works or
  whether they move; a recorded date later than the current UTC date is
  future-dated and wrong. This governs the repository's own records only — an
  exchange's effective dates remain venue-local civil dates keyed to the
  opening day (LAW-NO-FABRICATED-DATES).
- **LAW-SESSION-NOT-EXPIRY** — an instrument's **termination of trading,
  expiration, settlement, marker or fixing instant is never a session
  boundary**, and this crate does not model it at any resolution. The crate
  answers when a *market* accepts and matches orders. When an individual
  *contract* stops trading is instrument-lifecycle data, owned by the caller's
  catalog and its provider adapters. A daily close enters a profile only when
  the operator states it in **session language** — "trading halts", "trading
  ceases daily at", "a daily maintenance period from X to Y", a `TRADING
  HOURS` row, or a venue feed's own close or halt event. A **calculation
  window**, an **order-entry cutoff**, or a **termination-of-trading row** is
  none of those, even when it is printed adjacent to the hours. The tell is a
  table in which several products share one hours cell while each carries its
  own end time: the shared cell is the session and the per-product times are
  expiries (CME's `SER-9624` event contracts are the worked example). A close
  that coincides with a settlement or fixing instant is still a close when a
  T1 statement or a T2 feed observes it as one; the coincidence neither proves
  nor disqualifies it. A source that states only an expiry leaves the session
  unsourced.
- **LAW-HOLIDAY-SCOPE** — a change confined to one trade date or a bounded
  run of dates is date-exception data, never a normal-week revision. This
  includes full closures, early closes, late opens, pauses, reopenings, extra
  sessions, trade-date reassignments and changes to regular, extended or
  order-entry phases. An actual recurring-grid change remains a schedule change.
  All these arrangements are in scope for complete served calendars. Data lives
  in per-family static tables under `schedules/`, sourced at T1 or T2 with its
  tier and document id in each row. Scalar boundaries represent only what they
  can state exactly; complete replacement blocks represent other arrangements
  through the existing `ExceptionBlock` engine (#93), and such rows ship in
  eight family tables. Where an arrangement is still unmodelled, its absence
  remains a gap, not a complete calendar or an approximation.

  The target is the permanent 2010 floor, or the identity's later sourced
  launch, through what the operator has published unconditionally and with
  enough detail to state the sessions. Publication horizons are per scope;
  preliminary dates and missing hours do not certify ordinary trading. Reuse
  captured evidence and retrieve missing or revised material. An
  unavailable source is a recorded gap with a closing condition and, for a
  served scope, a blocking issue; it does not waive the completeness gate.
  Operators that observe no holidays need affirmative evidence instead of an
  invented table. Dormant calendars are completed before consumer activation.

  **What ships is the verification ledger's `Holidays` column**, fenced against
  each identity's `holiday_coverage()`. Keep these actual audited windows and
  counts unchanged until their data changes. Within a window, a date without
  a row is audited normal, while `Unsourced` expressly withholds that claim;
  outside the window the table has no answer. Complete coverage must account
  for those gaps and any replacement data, not merely the window endpoints.
  Built-in data applies by default. A venue `Exchange` combining families
  retains only their agreed holiday rows; disagreement is `Unsourced`, never
  silence. Such broad intersections remain labelled partial and cannot stand
  in for a served instrument's complete family/scope calendar.

  **The venue speaks for its profile clock (2026-09-30 decision, issue
  #153; completed by the 2026-10-09 amendment).** Each venue `Exchange`
  serves one session clock — `cbot`'s is the grain grid, `cme`'s the
  equity-index grid, `comex`'s and `nymex`'s the energy grid. The venue's
  holiday table is the **verbatim mirror** of its clock family's table:
  wherever the clock states a row the venue ships that row — kind, tier and
  document id unchanged — wherever the clock audits the date normal the venue
  ships no row, and wherever the clock itself withholds the venue inherits
  the `Unsourced` marker. A routed family that prints a different arrangement
  on a date the clock answers keeps its sourced row in its own family table,
  where the consumer's exact-family routing (#118) reads it; the venue's
  evidence file names the disagreements per era, so the dissent is
  disclosure, never a refusal of the whole date. The 2026-09-30 decision
  began this rule for clock-normal dates (issue #153; the data move #242);
  before the 2026-10-09 amendment a clock-family row another routed family
  did not match shipped `Unsourced` while the dissent was resolved beside it
  — that residue is retired, and a venue withholds only what its own clock
  withholds.

  An explicit caller `Closed` or `ReplaceSessions` record takes precedence over
  the built-in date arrangement; the caller's `DayPolicy` then clips the result.
  Caller data does not improve the built-in ledger's completeness claim.
  Lookups remain bounded and allocation-free on the built-in hot path.
- **LAW-EVIDENCE-FILES** — narrative evidence lives in
  `docs/evidence/<owner>.md`, one file per venue or key, and never in a source
  module. A schedule module carries its rule data and, beside each revision
  row, one line: the effective day, the tier, the document id and a short
  label, plus a link to the evidence file. The evidence file holds the
  quotations, URLs, retrieval dates, conflicts, interpretive steps and residual
  risks, in enough detail that a reader can re-verify every row from the bytes
  in the research store. A fence checks that every row's day appears in its
  evidence file. The verification ledger row is a fixed shape — key, owner,
  tier, service tier, horizon, reviewed-on, gap kind and at most three
  sentences of basis — and never a narrative. A module touched for any reason
  moves its remaining narrative out in the same change; a new module never
  carries one.
- **LAW-BOUNDED-WORK** — adding or revising an identity is one pull request
  sized to a working day: the current schedule at T1 or T2, the dated changes
  the service tier requires, the holiday table, the tests, the evidence file,
  the ledger row and the registration list. It is not a research programme: no
  multi-agent adversarial cycles, no channel tunnelled around after it has
  refused twice, no archaeology beyond what the tier obliges. What a bounded
  task cannot source is recorded as a gap with what would close it, and for a
  served identity that gap becomes an issue (LAW-FOLLOW-UPS-ARE-ISSUES). A
  bounded research attempt can end with a gap; the served-scope completeness
  claim and release gate cannot pass over it. The store's public home is the
  `SharurTrading/exchange-hours-evidence` repository, which mirrors the
  working store byte for byte; the working copy for capture and review work
  is a local clone or sparse checkout of it, and only the evidence file is
  committed to this repository.
- **LAW-WATCH** — a served identity is reviewed on a cadence recorded in its
  ledger row: monthly for a family that has changed within the last year,
  trades on a 24/7 grid, or ships a built-in holiday table (the operator
  republishes its holiday calendar yearly and issues errata), quarterly
  otherwise. A forward-dated row carries a
  confirm-by date and is confirmed against the operator before its effective
  day. Every schedule change ships in a tagged release with a CHANGELOG entry,
  so the consumer pins a version, never a commit. The monitoring entry points in
  `docs/schedules/sources.md` are the watch list.
- **LAW-FOLLOW-UPS-ARE-ISSUES** — a follow-up named anywhere — in a pull
  request, a commit message, a review reply, a ledger row, a plan, or a
  research note — is either done in that same change or opened as a GitHub
  issue before the change merges, and the issue number is cited where the
  follow-up is named. For a dormant identity the same obligation is met by
  recording the gap and its closing condition in the evidence file. A
  follow-up that is never recorded is a claim that it was never needed.
- **LAW-AGENT-ATTRIBUTION** — an AI agent reaches this repository through a
  human's account, so every GitHub artifact it authors **opens by naming the
  exact model that wrote it**, before the substance rather than after it: a
  pull-request or issue title and body, a comment, a review, a review reply, an
  inline review comment, a release note, or any other post. The statement names
  the model, and the harness when the harness is what a reader would otherwise
  have to guess: *"Posted by an AI agent running as `<model>` (`<harness>`),
  using the maintainer's GitHub login."* The rule binds **coding agents and
  review agents alike** — a review report reads as the maintainer's own
  judgement to everyone who does not already know, which is the whole reason the
  law exists — and it binds from its adoption onward, so history is never
  rewritten to satisfy it. An agent's commit message carries the same
  attribution as a `Model:` trailer naming the exact model. **The crate's own
  files never carry it**: a changelog entry, an evidence file, a plan note and a
  code comment record the work and the date it was done (LAW-UTC-DATES), never
  the worker, because the attribution belongs to the post and not to the
  product.
- **PROC-DEP-DECIDE** — a dependency finding is an organization decision before
  it is anything external. Whenever work in any SharurTrading repository finds
  that a dependency — crate, library, framework, toolchain, or service — may be
  defective, unsafe, or wrongly chosen, including any dependency behavior that
  makes a repository's own law impossible to follow (hidden retries that defeat
  mutation rules, hidden runtimes that defeat runtime ownership, silent pooling
  that defeats admission control, or any behavior that compromises secret
  handling, cancellation, or ordering guarantees), the discovering agent files
  an issue in the affected repository — or in the platform repository when the
  finding spans repositories — and does nothing else externally. That issue
  carries the evidence (pinned versions, dependency-source citations, affected
  rule IDs) and the operator's requirements; it does not prescribe an upstream
  fix. Engagement outside the SharurTrading organization — opening, commenting
  on, or reacting to issues or pull requests in any third-party repository — is
  an operator decision under PROC-DECIDE, taken only after the internal issue
  exists and the organization has investigated depth and blast radius. An agent
  may draft the upstream report when the operator asks, but never publishes it:
  no agent opens an out-of-organization issue on its own initiative, no matter
  how obvious the upstream responsibility, how small the fix appears, or how
  certain the defect. If the internal investigation concludes the fault is
  upstream, the outcome is a recommendation recorded on the internal issue, and
  external filing remains the operator's act. Canonical text: SharurPlatform
  PR #1007.

## The consumer contract

SharurPlatform owns the map from instrument roots to `MarketHoursKey` and from
venue namespaces to `Exchange`; this crate never maps symbols, roots, product
codes or MICs. The consumer must cover every venue namespace its adapters admit
with a family map, must mark a trade-type variant with its variant flag when it
maps one to its underlying family, must clamp historical walks to the
instrument's own listing window and the supported calendar floor, and must
depend on a tagged release. The consumer must handle coverage errors explicitly
and route each instrument to its exact supported family or documented venue
scope, not a partial broad intersection (#118). The ledger and coverage API
state actual supported ranges; an unknown date is not a market closure.

## Modeling conventions

- **UTC in, UTC out.** Every *timestamp* crossing the public boundary is a
  `jiff::Timestamp`. Use `jiff::civil::Date` for date-only trade dates and
  civil-day queries. The schedule's IANA zone interprets session rules in
  seconds since local midnight.
- **Closes are end-exclusive.** An instant equal to a close is closed.
- **`open_ssm >= close_ssm` wraps** into the next local day. Equal endpoints
  encode one complete local-day span; omit a rule to express no session.
- **DST bias is asymmetric on purpose.** In a repeated local interval,
  opens resolve to the earlier instant and closes to the later instant. A
  wall time inside a gap resolves to the first instant after the gap.
- **Boundaries, trade date and `order_entry` are required; `regular` is
  declared.** The session boundaries (the union of every executable phase) and
  the trade date are what every consumer purpose depends on. `order_entry` is
  required because it keeps a queue out of `is_open`. `regular` is an
  operator's explicitly published regular-trading-hours session where one
  exists and is otherwise empty with a one-sentence declaration beside the
  table; an empty `regular` needs no further proof. Auction calls, pre-open and
  other order-entry-only windows are `order_entry`; post-close and
  trade-at-last sessions are `extended`. Lunch breaks are gaps, not rules.
- **Cash-equity venue envelope.** An `Exchange` cash-equity profile is the
  availability union of the venue's automated order-capable systems within the
  row's documented scope. Include executable and accepted order-entry phases.
  Exclude pure reporting, cancellation-only, enquiry and administrative states,
  and systems that are separately modelled identities.
- **Product-neutral family selection.** `MarketHoursKey` names a sourced
  schedule family. A venue-keyed default is not permission to use that clock
  for every product listed there; the consumer's map decides.
- **Trade dates and state.** A containing session's trade date is normally the
  venue-local date of its final close. Same-trade-date gaps are `Closed` —
  the crate has no halt concept, because an event-driven halt is not
  scheduled hours or a holiday (2026-10-03 amendment, #264) — except that a
  sourced continuously traded-week profile can retain an
  operator-designated gap of no more than four hours as `Maintenance`.
  Inter-trade-date gaps no longer than four elapsed hours within one ISO week
  are also `Maintenance`; longer gaps are `Closed`. The four-hour bound and
  the ISO-week test are **crate policy**, chosen so a consumer can compress
  maintenance out of a chart; they are tested as policy, not
  sourced per identity. `is_maintenance` must remain exactly the maintenance
  case of `session_state`. An order-entry-only queue persisting past the
  session's close — CME's Post-Close period is the worked example — is dated
  by the session it feeds: the next session's trade date, never the civil day
  the operator prints the queue on. The operator's own T1 Post-Close notice
  (CME Globex notice 20160530) describes it as order entry "for the next trade
  date" that "should not be considered an extension of the current day trading
  session", while the operator's T2 trading-hours service prints those queue
  events carrying the closed day's trade date; this convention resolves that
  conflict in favour of the session the queued orders feed (2026-10-03
  decision, issue #152).
- **Family holiday exceptions.** A closed date normally removes its complete
  trading day, including the prior-evening wrap. Preserve a sourced family
  exception when the operator assigns continuous weekend trading to the
  following open business date; CME cryptocurrency rolls a closed Monday's
  weekend block into Tuesday instead of deleting it.
- **Exchange-level boundaries, not per-security auction outcomes.** When an
  operator publishes a nominal phase boundary but randomizes the actual
  uncross per security or group, prefer the published nominal boundary when
  the randomized seconds only move an adjacent phase handoff; use a
  conservative envelope when that is the profile's stated scope. Never imply
  exact ticker-level uncross timing.
- **A support boundary never splits a session.** Retain the sourced baseline
  in force at the 2010 floor, all later changes, seasonal selectors, and the
  context needed to return complete sessions crossing New Year. Never remove
  source artifacts or Git history; the 2026-09-27 amendment cancelled the
  Stage 5 removal programme (#117, reverted by #185), so pre-2025 runtime eras
  stay and their known gaps surface as explicit coverage verdicts until they
  close as data. Requests before the floor use the explicit error contract
  from #115. Genuine later launch closures remain known closures, distinct
  from unsourced dates. Generic fixed-snapshot and date-arithmetic tests may
  still use dates before 2010.
- **Executable windows are the priority.** A gap in a phase where a trade can
  print is materially more serious than a gap in an `order_entry` window.
  Close executable-hours gaps first, and when recording a gap say which kind
  it is.
- **A sourced baseline is not automatic carry-back.** Establish the state in
  force at the 2010 floor from admissible evidence, including earlier documents
  when needed. A later observation alone does not prove the intervening period
  complete. Preserve existing carried/intersection states with their disclosed
  gaps during migration; they must not become complete merely because earlier
  years were removed. Each ledger row's **horizon** continues to describe where
  its existing rows are carried rather than sourced until #117 updates the
  data and its records together.
- **Prefer the sourced intersection to omission.** When a phase's endpoints
  are sourced at two values and only the changeover day is undated, serve the
  window that holds under every sourced state and withhold only the disputed
  remainder. The same rule governs a source conflict that lineage cannot
  settle. A knowledge boundary may only **widen**: hold a bound at its
  narrowest sourced value across the whole undated span rather than granting it
  early and withdrawing it at a capture. A row that lengthens or creates a
  wrapping overnight close is keyed to the following Monday, so a mid-week key
  never reports the previous evening's leg running past the close in force
  when it opened; a row that changes only daytime bounds keeps its artifact's
  date.
- **An undated changeover is a disclosed residual, not a refused day
  (2026-10-04 decision, closing #79, #123 and #259).** "Prefer the sourced
  intersection to omission" governs the completeness verdict as well as the
  encoding: when a phase's endpoints are sourced at two values and only the
  changeover day is undated, and the hunts for a dated artifact have closed
  negative on every operator channel, the crate serves the sourced
  intersection — the window that holds under every sourced state; for an
  arrangement whose states are printed only by captures inside a dated
  regime, the regime's own dated start — and records the disputed remainder
  as a residual in the owner's evidence file: what is served, what the
  disputed remainder is, and the named closer (a desk answer or a dated
  artifact) that replaces the residual with exact data as a normal schedule
  fix. Such a span never refuses dates through a declaration: a residual is
  disclosure beside a served answer, and no answer the served window gives is
  wrong under any sourced state — an order-entry onset that may have been
  earlier is under-reported exactly as an omitted queue would be; an onset
  served from a regime's dated start may over-report the first disputed day's
  earliest slice; and no matching boundary moves in either direction. A phase-level declaration remains the honest shape
  only while its hunts have not closed negative, or while no sourced state
  pins one side of the span, or while the served answer would be wrong under
  a sourced state; the retirements of 2026-10-04 were examined against each
  of those tests before they shipped.
- **A whole evidence span between sourced states is a bridged residual, not a
  refused region (2026-10-06 decision, issue #296).** The maintainer's
  principle of 2026-10-05: with sourced hours on both sides of an evidence
  gap, the gap's dates are not refused wholesale. The undated-changeover rule
  above generalizes from one changeover to a span: when a family's audited
  holiday windows leave a gap with a window on **each** flank, and the normal
  week itself is sourced across the gap, the span's session questions answer
  from the normal week the timeline serves — the intersection of the
  flanking states, the narrowest sourced value where they differ — while the
  holiday layer is honestly absent. The absence is a typed residual reported
  beside the served answers (`CoverageGapReason::HolidayWindowsBridged`),
  never a fabricated "no holiday" and never a refusal of the whole date: no
  closure is asserted that no operator statement witnesses, a witnessed
  recurring arrangement (the operator declaring the same closure every
  observed year, the `coinbase_derivatives` 2022 Thanksgiving shape) arrives
  as table data with its own audited window and shrinks the bridge as the
  family sweeps land, and a typed refusal elsewhere carries the normal-week
  baseline it sits inside so a consumer can make its own call. A span with
  only one flank — below the first window, above the last — is not bridged:
  it stays the recorded gap, closed family-by-family or by a maintainer
  ruling. **Amended 2026-10-07 (UTC), closing the Tier-2 question of #296:**
  the bridge extends to the one-flank span **below the first window**. On a
  date there whose normal week the identity sources, the session questions
  (`session_bounds`, `is_open`, `is_accepting_orders`, `is_order_entry_only`,
  `trade_date`, `session_state`, `session_profile`) answer from the sourced
  week exactly as they do on a two-flank span, while the holiday-table
  classification (`is_closed_trade_date`, and any other query that reads the
  table's classification) refuses the enriched `UnresolvedGap` — the
  normal-week baseline travels beside it — because a one-flank date has no
  bracket: nothing witnesses the holiday layer, and the crate's accuracy bar
  ("nothing answered where it cannot back") forbids a "not closed" answer
  there. That asymmetry is the ruling's substance: two flanks bracket a span,
  one does not. No new verdict kind exists: the metadata reports these spans
  as the same `CoverageGapReason::HolidayWindowsBridged`, `coverage_on` stays
  `OutsideCoveredRange`, and `complete_ranges` keeps excluding them. The
  scoping is **below-first only**: dates above the last window are not an
  evidence gap — the operator's publication horizon governs them
  (LAW-HOLIDAY-SCOPE) — and they keep refusing exactly as before.
- **A knowledge boundary is the first source that lists the modelled
  product**, not merely the earliest source that survives. Check the contract
  set, not just the grid, before keying a row to an edition.
- **"Unsourced" means "not worked up", never "no source exists".** Say a row
  is unmodelled before an era and say what would close it; do not write that
  nothing survives unless the predecessor channels have actually been searched.
- **Absence is `None`.** Boundary queries return `Option`; never fabricate a
  degenerate session. No public code path may panic or hang.

## Structural rules

- **STYLE-MOD-DECLS** — `mod.rs` contains only the copyright header, module
  documentation and attributes, out-of-line module declarations, and re-exports.
  Type definitions, functions, `impl` blocks, constants, statics, macro definitions
  and test bodies belong in focused sibling files. Enforce this for new modules
  and `mod.rs` files changed by the task; do not launch an unrelated repository-wide
  cleanup. If you touch a mod that has not enforced this yet, it is your duty to
  enforce it at the time of implementation.
- `Exchange` and `MarketHoursKey` are `#[non_exhaustive]`: identity additions
  are minor releases, not breaking ones. Never remove that attribute, and never
  remove or rename a variant outside a major release. A dormant identity is
  kept for exactly this reason: its wire name may already be persisted by the
  consumer. A breaking identity or wire-format change requires explicit
  authorization, an appropriate SemVer release, a changelog migration note and
  exhaustive cleanup; never perform one as drive-by cleanup.
- `Exchange`, `Exchange::ALL`, and `Exchange::as_str` are generated from
  **one table** (the `exchanges!` invocation in `exchange/table.rs`): adding a
  venue is one new row, and neither `ALL` nor the name table can omit it. The
  compiler then forces the remaining in-crate exhaustive match —
  `hours_for_exchange` in `presets/historical.rs` (no catch-all arm). The same
  edit must also reach the region list in `bulk.rs` when a bulk builder covers
  the venue, and `ALL_EXCHANGES` + `EXCHANGE_VARIANT_COUNT` in
  `tests/contract/session_invariants/identity_expectations.rs`.
- `MarketHoursKey`, `MarketHoursKey::ALL`, `MarketHoursKey::as_str`, and its
  serde implementations likewise come from the single `market_hours_keys!`
  table in `futures_profile.rs` / `futures_profile/key_serde.rs`. A new key
  must also reach the handwritten key expectations, the verification ledger and
  the public profile tests; those fences are compared against `ALL`, never
  generated from it.
- One canonical `snake_case` name per identity, shared by serde, `as_str`,
  `Display`, and `FromStr`, and it is stable: a rename breaks persisted data.
  Serde uses the canonical strings in every format; never restore
  derive-generated enum ordinals. `FromStr` rejects unknown names with
  `ParseExchangeError` or `ParseMarketHoursKeyError`.
- Production source files stay cohesive and reviewable, ordinarily at or below
  500 lines of **code**. This is a source-reviewability guard, not a size
  limit: split independent responsibilities, but do not fragment a coherent
  module to satisfy a smaller count, and never split a module to make room for
  narrative — narrative belongs in the evidence file (LAW-EVIDENCE-FILES).
  Test files are exempt.
- Schedule profile tables and holiday tables are `static` so calendars can
  borrow them allocation-free.
- `ExchangeCalendar` represents either `CalendarSource::Exchange` or
  `CalendarSource::MarketHoursKey`. Both sources must support the same
  date-aware query surface. Keep the calendar `Copy + Send + Sync + 'static`
  and built-in hot-path queries allocation-free over bounded scans; holiday
  lookup is a binary search over a sorted static table.
- Identity-dependent topology belongs on the date-aware identity calendar. A
  detached `MarketHours` snapshot must remain exactly the caller-supplied rule
  set; never guess a family from coincident rules. Always-open calendars have
  no final close and return no trade date.
- **Instant-only selection.** Every public entry point that resolves an
  identity to a schedule for a moment in time requires the caller's instant,
  and there is no clock-less "current" routing between eras. `session_profile`
  remains the one static current-*table* accessor; it selects no era and, for
  a seasonal or cross-zone identity, is documented as the state it holds. This
  is what makes backtest and live one code path; do not reintroduce a second
  selector. Detached fixed-snapshot query adapters remain compatibility
  contracts. The approved identity-backed coverage migration (#115) changes
  return types to `Result` with a documented breaking release and consumer
  migration (#118); do not remove identities or change their wire formats.

## Adding or revising an identity

Treat the following as one change set, sized to LAW-BOUNDED-WORK. The repeated
expectations in production, tests and documentation are deliberate coverage
fences; compare them against production data, never generate them from it.

1. **Admission.** Say why the identity is served or which planned market it
   belongs to (LAW-SERVICE-TIERS). Record the service tier in the ledger row.
2. **Identity.** Add the canonical enum row in the `exchanges!` or
   `market_hours_keys!` table, with a stable `snake_case` wire name and public
   variant documentation. Never rename an existing row as part of an hours
   correction.
3. **Schedule data.** Add or revise the owner's static profile with one
   citation line per row and a link to `docs/evidence/<owner>.md`, which holds
   the evidence at its tier. Follow `docs/schedules/updating.md`. Give an
   identity its own named profile even when its hours coincide with another.
   Add dated revision rows only for unconditional, day-level changes at the
   required tier; record an unsourced gap in the evidence file (and as an
   issue for a served identity) instead of inventing a date.
4. **Holiday table.** Add the family's holiday and early-close table from the
   operator's published calendar, to the depth the service tier requires.
5. **Routing.** Add the arm to the no-catch-all `hours_for_exchange` or
   `hours_for_market_hours_key` match, dispatching to the `profile_at`
   selector; the date-aware `calendar_for_exchange` /
   `calendar_for_market_hours_key` surface needs no arm but every history,
   cutover and boundary test exercises the identity through it. A cross-zone
   or seasonal selector also needs date-aware transition coverage.
6. **Regional membership.** Add a venue to the appropriate `bulk.rs` region
   list when a built-in bulk builder should include it.
7. **Independent contracts.** Update `ALL_EXCHANGES` / `EXCHANGE_VARIANT_COUNT`
   or the handwritten key lists, and add every observable dated change to
   `HISTORICAL_CUTOVERS` (or `HISTORICAL_INSTANT_CUTOVERS` for a stated
   intraday boundary), recording the local opening day for a wrap.
8. **Public-surface tests.** Add a per-identity baseline for the published
   open and the instant before it, the phase classification, every lunch or
   maintenance gap, the end-exclusive close, the weekend boundary, at least one
   holiday and one early close where the table has them, and the serde form.
   Test both sides of every recorded cutover at venue-local midnight and
   mutation-check each cutover fence. Put growing suites behind a thin
   top-level harness and per-identity submodules.
9. **User-facing records.** Update the ledger row in
   `docs/schedules/verification.md` (fixed shape, service tier, horizon,
   cadence), the README coverage counts (derived by the fences), the source
   set in `docs/schedules/sources.md` when a new monitoring entry point is
   needed, and `CHANGELOG.md` under `[Unreleased]`.
10. **Verification.** Run the complete quality and MSRV commands below.

## Lints and toolchain

- **Clippy pedantic is the floor**, plus restriction lints that encode the laws:
  `unwrap_used` / `expect_used` / `panic` / `todo` / `unreachable` (LAW-PANIC),
  `print_stdout` / `print_stderr` / `dbg_macro`, and the `disallowed_*` family
  (LAW-DETERMINISM). Configured in `Cargo.toml` `[lints]` and `clippy.toml`.
  CI runs `-D warnings`, so a pedantic warning fails the build.
- **`missing_docs` is denied** — every public item, including every enum
  variant, carries a doc comment.
- **LAW-IDIOMS** — New and changed Rust code follows the
  [Rust idioms and patterns review guide](docs/rust-idioms-and-patterns-review.md),
  and review findings cite its check IDs. A reviewer names every pre-existing
  anti-pattern or non-idiomatic idiom the change exposes — inline where it is in
  the diff, in the review summary where it is outside it — so it is fixed or
  opened as a tracked issue (LAW-FOLLOW-UPS-ARE-ISSUES). Pre-existing code is never
  grandfathered: an allowance or a tracked issue records the idiomatic outcome,
  not permission to keep or repeat the pattern. Review verifies that new code is
  idiomatic, not merely that it compiles. The guide is a pure Rust guide and must
  not be edited or used as a place to store platform-specific rulings; those
  belong in this file, and the guide points here.
- **Suppressions are `#[expect(..., reason = "...")]`, never bare `#[allow]`**,
  and only where the lint is wrong for a stated reason. Tests are exempt from
  the panic-family lints via the `allow-*-in-tests` switches in `clippy.toml`.
- **Markdown is linted by `markdownlint-cli2`, pinned at `0.23.3`** — run as
  `npx markdownlint-cli2@0.23.3`, configured in `.markdownlint-cli2.jsonc`,
  where every deviation from the default rule set carries its reason, and
  enforced by the `markdown-lint` CI job. Evidence-file quotations,
  `### Documents` tables and the verification ledger are never reworded to
  satisfy a rule; the config withholds the rules those bytes require
  (LAW-EVIDENCE-FILES).
- **Toolchain** is pinned in `rust-toolchain.toml` to the version the consuming
  platform builds with; the *minimum supported* version is `rust-version` in
  `Cargo.toml` (1.95) and is exercised by the `msrv` CI job. Raising either is
  a deliberate change: update `rust-version`, the CI matrix, and the README
  badge together.
- **CI runs on GitHub-hosted runners only** — `runs-on` names an explicit image
  (`ubuntu-24.04`), never a self-hosted label.
- **Dependencies** are checked by `cargo deny` against the allow-list in
  `deny.toml`; a new dependency whose licence is not listed fails the gate.

## Verification

Run the quality and Markdown gates before marking a change complete. The
embedded database check contacts IANA and fails if freshness cannot be verified.

```bash
cargo fmt --all --check
cargo run --locked --quiet --package xtask -- verify-embedded-tzdb
cargo check --locked --package exchange-hours --no-default-features
cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
cargo nextest run --locked --workspace --all-features --all-targets --no-fail-fast
cargo test --locked --workspace --all-features --doc
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps
cargo deny --locked --workspace --all-features check
npx markdownlint-cli2@0.23.3
```

The MSRV job builds on a second toolchain, so it is a separate command:

```bash
cargo +1.95 check --locked --workspace --all-features --all-targets
```

## Reviewing a change

A review is a second retrieval, not a reading of the first. The reviewer did
not write the change, verifies every claim against the bytes the change cites
rather than against the pull request's description or its own tests, and
writes the report from what the reviewer reproduced. A value invented anywhere
— a table row, an evidence-file cell, a sentence of prose, a pull-request body
— fails the review whatever the test status, because this crate's only product
is the claim that its values are sourced. To run one: give the reviewer this
section, the pull-request number and the evidence-repo path — a local checkout
of `SharurTrading/exchange-hours-evidence`, the store's public home. Claims
verify mechanically against that checkout with
`cargo xtask verify-evidence <document-id>`.

1. **Work in a worktree at the head commit**, never in the main checkout
   (`git worktree add --detach <path> origin/<branch>`). Run the full
   Verification chain there and record the head hash the verdict applies to;
   a later push is a new review.
2. **Classify every changed file**: data (schedule or holiday module), evidence
   file, test, ledger or README or CHANGELOG, plan, charter. Each class has its
   own checks below, and a charter or plan edit is called out in the report as
   such even when it is right.
3. **Retrieved rows.** For every row of a table under a hundred rows, and for
   every row of an unusual kind plus one row in five of the rest of a larger
   one, chosen by the reviewer: resolve the document id through the evidence
   file's `### Documents` table to the evidence-repo artifact, confirm its
   sha256 reproduces, find the verbatim in the bytes, and compare date, kind,
   instant, tier and the event-date-to-trade-date conversion. A quoted string
   that is not in the cited artifact is a defect even when the value is right.
4. **Derived rows.** Recompute the derivation with the reviewer's own parser
   from the input tables at the head commit — the ones step 3 has already
   verified where the change touched them — never by reading the change's
   routing constants or test lists back, and compare row by row; every derived
   row's document
   id must be one an input row cites on that date. A handwritten list in a
   test is a fence only when it is compared against something independent of
   the module; a list that copies the module fences nothing and the report
   says so.
5. **Prose is data.** Every instant, date, kind, count, family name, document
   id and window in an evidence file's prose, a module's doc comment, the
   CHANGELOG and the pull-request body is checked against the module, the
   family files or the artifact, exactly as a row is. A `no row` or
   `audited normal` claim is checked against the artifact, which prints the
   ordinary grid. A sentence that says "read from", "verified", "confirmed",
   "the operator prints" or "per production" names its source, and the
   reviewer re-derives it from that source; a routing claim is checked against
   the consumer's map (read-only) and the crate's `hours_for_*` arms.
6. **Counts and windows.** Recompute every number in the ledger row, the
   README, the CHANGELOG and the pull-request body; the README counts must
   match what the fences derive, and the `Holidays` cell must match the
   module's coverage. Check the cadence cell against LAW-WATCH.
7. **Laws.** LAW-NO-FABRICATED-DATES (a capture dates the observation, never
   the state; rows keyed to the local opening day), LAW-UTC-DATES for every
   repository date, LAW-SESSION-NOT-EXPIRY, LAW-PRIMARY-SOURCES (the tier in the
   row is the tier of the cited document), and LAW-FOLLOW-UPS-ARE-ISSUES: every
   follow-up named anywhere in the change has an issue number or, for a
   dormant identity, a gap with a closing condition in the evidence file.
8. **Mutation.** Flip one shipped row in the worktree (a kind, an instant or a
   date) and confirm a test fails; if none does, the row is unfenced and the
   report names it.
9. **The report** states the verdict and the head hash; what was recomputed,
   with what tool, from which inputs, and the resulting counts; and each
   defect as file, cell or sentence, the value in the change, the value in the
   source, and the source's path. Data defects and prose defects that state a
   wrong instant, date, status, count or sourcing basis block the merge;
   everything else is advisory. A fix is accepted only by re-running the
   affected checks on the pushed commit, never from its description.
10. **Record** the review in the evidence repo's `STATUS.md` (head hash,
    verdict, defects) and post it on the pull request, which — like every other
    post an agent makes through the maintainer's account — opens by naming the
    exact model that wrote it (LAW-AGENT-ATTRIBUTION).

- **PROC_REVIEW_AGENTS** — If you are reviewing an open github PR, leave inline and outside diff comments (and a summary if needed), the type of comment should depend on if it is possible or suitable to do inline. On each comment attribute your model name in line with PROC-ATTRIB.
- **PROC-POST_REVIEW** Assess all inline and outside diff comments + summaries. You have final say on what is valid but all comments must be resolved before we can merge due to rulesets.
- **PROC-ISSUE-CLAIM** — When the operator directs an agent to find and solve an issue itself —
  "take an open issue and implement a full fix, then open a PR and stop until reviewed", possibly
  narrowed by a difficulty label — and not when the operator names a specific issue, the agent
  claims the issue before any work begins. Read every comment on the issue — all of them, not
  just the latest — and confirm it is free: no other agent or session has claimed it, and no open
  PR already addresses it. Another agent's claim is never dismissed or worked around; a claim
  stands until its PR merges or the operator releases it. If the issue is free, immediately
  comment on it that it is taken, naming the exact model identifier per PROC-ATTRIB; then
  implement the complete fix and open a PR referencing the issue, and STOP — the turn ends when
  the PR is open. Wait for operator review: do not poll CI or act on its result — a green run is
  not permission to continue — do not merge, and do not start another issue. If the issue is not
  free, choose a different matching issue; if none is free, say so and stop.

## Housekeeping

- Record user-visible changes under `[Unreleased]` in `CHANGELOG.md`; session
  data corrections go under **Fixed**, new identities under **Added**, holiday
  table additions under **Added** with the years covered. A PR that bumps the
  version in `Cargo.toml` is a release cut: it retitles `[Unreleased]` to the
  dated version section, and the tag follows the merge. Follow
  [`RELEASING.md`](RELEASING.md) for the cut, tag, publish, and verification
  sequence. Every schedule change reaches the consumer only through a tagged
  release (LAW-WATCH).
- The README's version and MSRV badges read from crates.io; do not
  re-hardcode them. Every count the README states is derived by a fence in
  `tests/schedule_documentation/`; when a claim in the README stops being
  derivable, delete the claim rather than hand-maintaining it.
