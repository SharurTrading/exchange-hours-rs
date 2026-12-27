<!-- SPDX-License-Identifier: MIT-0 -->

# `coinbase_derivatives` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`coinbase_derivatives.rs`](../../src/calendar/schedules/futures/us/coinbase_derivatives.rs)
- **Source sets:** [`US-COINBASE-DERIVATIVES`](../schedules/sources.md#us-coinbase-derivatives)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

**Gap: order-entry** — the trading session is sourced; what is undated is a queue or post-close phase in which no trade can print. Closed before FairX's exact 2021-06-28 08:00 CT launch, which the operator's homepage banner states; the first session opens at the launch, with no Sunday-evening session before it. The 23x5 grid, Sunday–Friday 17:00–16:00 CT with a daily 16:00–17:00 break, is stated by the four 2021-06-04 launch certifications and restated by every later dated filing through #2026-24, so no revision separates the launch from the 2026-09-11 review date. The Pre-Open phase is documented from 2021 without a time and its 16:50 CT start is first witnessed in a 2025 capture, so it enters at a knowledge-bound 2026-09-11 review row (verified current, onset undated); the dated profiles before it carry no Pre-Open. Since #2026-24 (on or after trade date 2026-05-04) most CDE futures trade 24x7; this default is the grid that copper, platinum, nano crude oil, natural gas and Mag7 + Crypto equity index futures retain. The 24x7 family, with its weekly Friday, quarterly weekend and ad-hoc maintenance windows, is out of scope; no product-family key is claimed.

## Revision rows

- 2026-09-11 — T1 — 2026-09-11 review: verified current, onset undated — the knowledge-bound row that adds the 16:50–17:00 CT Pre-Open queue to the sourced 23x5 grid.

The row's own tier is the tier of the artifact it rests on: the operator's own
market-hours documentation page, read in a 2025 capture. The row makes no onset
claim and never moves forward; a Coinbase Derivatives artifact that states the
Pre-Open on a day-level effective date replaces it.

Two further boundaries are in `profile_at` rather than in the `revisions!`
block, because neither is a venue-local-midnight revision and neither is a
revision row. The launch is an exact instant, 2021-06-28 13:00:00 UTC
(08:00 CDT), stated at T1 by FairX's own homepage banner; everything before it
is a sourced closure. The one-off launch-day profile then hands over to the
recurring 23x5 grid on 2021-06-29, the first full day, and the Monday-evening
session that runs into the next day is identical in both, so the handover never
splits a running session.

## Dated selectors

Day-level boundaries this identity's `profile_at` selects on directly, outside
any `revisions!` block. They are invisible to the module-declaration fences, so
they are recorded here in revision-row grammar and checked against
`HISTORICAL_CUTOVERS` / `HISTORICAL_INSTANT_CUTOVERS` in
`tests/contract/session_invariants/historical_expectations.rs`.

- 2021-06-28 — T1 — FairX homepage banner, 2021-06-22 capture — an exact-instant boundary at 2021-06-28 13:00:00 UTC (08:00 CDT), selected in `profile_at` rather than as a tuple; `HISTORICAL_INSTANT_CUTOVERS` records the same instant.
- 2021-06-29 — T1 — the same four 2021-06-04 launch certifications — the one-off launch-day profile hands over to the recurring 23x5 grid on the first full day; the Monday-evening session is identical in both, so the handover splits no running session.

## Holidays

**Coverage:** 2021-06-28..2027-01-04 (inclusive trade dates). Tier: T1 throughout.

Below the window, the pre-launch span 2010-01-01..2021-06-27 answers its **session** questions as the one-flank bridged residual since the 2026-10-07 ruling (AGENTS.md "Modeling conventions", #296 — the metadata reports `HolidayWindowsBridged`, the complete-calendar claim stays withheld) while the **holiday-table classification** (`is_closed_trade_date`) refuses a typed `UnresolvedGap` on every span date: nothing witnesses a pre-launch holiday layer, and the sourced pre-launch grid answers the venue closed.

The venue profile is CDE's recurring 23x5 futures grid, so every row is the **intersection** of
the product groups the operator's notices list on that grid. Where any group on it closes for the
date the row is **closed**; where none closes but any ends early the row is an **early close** at
the earliest printed instant. Either way the venue never reports a window in which no product on
the grid can print, and every group's own printed cell is quoted on the row, so a session the
venue row withholds stays visible.

Three closures exercise the first half of that rule and each names the session it withholds. On
2023-06-19 and 2024-06-19 the notices close Equity and Energy (and, in 2024, Metal) while their
`Crypto Products` row prints a full `06/18 17:00 CT 06/19 16:00 CT` session — and crypto was on
**this same 23x5 clock** then, because CDE did not enable 24x7 trading until 2025-05-09. On
2025-06-19 a `23x5 Crypto` row prints that same session beside the closed `Energy & Metal` row,
with a separate `24x7 Crypto` row open as well. All three trade dates ship as `closed`.

The window opens at the venue's first trade date, FairX's launch Monday 2021-06-28. It closed at
2026-09-07 from the first shipment until 2026-11-18 UTC, when notice **26-41** ("2026 Thanksgiving
Schedule", posted 11/17/2026) was retrieved and extended the window to **2026-11-27**, the last
trade date that notice publishes. The dates between 2026-09-08 and 2026-11-25 carried no 23x5
arrangement — the only notices issued in that span above 26-36 are the maintenance and product
notices recorded below as out of scope — so no row was available to ship there, and the
publication horizon governed. Notice **26-44** ("2026 Christmas Schedule") and its amendment **26-44.1**
("Updated 2026 Christmas Schedule", posted 12/17/2026, identical on the 23x5 grid; retrieved
2026-12-19 UTC) extend the window to **2026-12-28**, publishing 2026-12-24 (`early_close` 12:00 CT,
Energy/Copper/Platinum 12:45 CT), 2026-12-25 (`Closed`) and 2026-12-28 audited normal.
Notice **26-45** (issued 2026-12-22, retrieved 2026-12-27 UTC) extends the 23x5 window
through **2027-01-04** (#388). The operator's notices index lists no other 23x5 exception
between the Christmas and New Year schedules. Notices 26-40 and 26-40.1 cover Saturday
maintenance for 24x7 products only. Trade dates after January 4 remain outside coverage.

On a half day the groups can print different instants. On the Friday after
Thanksgiving and on Christmas Eve, the schedules vary by year. On 2021-11-26, 2023-11-24, 2025-11-28 and
2025-12-24 the Equity group printed 12:15 CT while Energy, and later Metals, printed 12:45 or
13:45 CT; in 2024-12-24 Energy and Metal printed 12:45 CT while the 23x5 Crypto group traded to
16:00 CT. **The row carries the earliest instant**, because a venue row must never report a window
in which no product on the grid can print. The other group's instant is quoted in the same line,
so the residual under-report is visible: for 2024-12-24 the 23x5 Crypto group really traded to
16:00 CT, and for 2025-11-28 the Energy & Metal group really traded to 13:45 CT.

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `CDE-MN-21-03` | 2021-07-05 .. 2021-07-05 | <https://assets.ctfassets.net/k3n74unfin40/5j6yZybmG6MbpPTLPauK7g/9c1d755fbccae82d8d8603ec935741c0/Market_Notice_21-03.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `5a73460829fc98288c754c7c0cf4230a716d5e4f3decac57bb76f32679dc57c3` |
| `CDE-MN-21-04` | 2021-09-06 .. 2021-09-06 | <https://assets.ctfassets.net/k3n74unfin40/3J67latBawdEG4jEjzpYnR/2a719ed20a044e29a419dc1411cfca70/Market_Notice_21-04.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `18872d6f3993a3e22f2dc0f982889b7b71d8971148ddedf6cfcba8fd0fe89c1d` |
| `CDE-MN-21-06` | 2021-11-25 .. 2021-11-26 | <https://assets.ctfassets.net/k3n74unfin40/2tUXFAck99wsMx6mdOxxrE/147cfabf288adaed696fc153b2aad05d/Market_Notice_21-06_-_Thanksgiving_Schedule.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `25ffa93abcd57af4fd46250baeac927075fe9d6b40e63f0f73461e4f8bf592af` |
| `CDE-MN-21-07` | 2021-12-24 .. 2021-12-24 | <https://assets.ctfassets.net/k3n74unfin40/7xnJ9WM8jTyCMzVhj7u7hh/058dfe0ec720df4bc6580071eb25acf0/Market_Notice_21-07.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `1cdafb6827367d7ee86f27b3c70d7e2fd0708c51eccb59cd7b20289905d7bad8` |
| `CDE-MN-22-01` | 2022-01-17 .. 2022-01-17 | <https://assets.ctfassets.net/k3n74unfin40/3eN7Oh4yWCpE24Bqa9Z6OT/85b4cac3126c48d0361a97cb0faf17c4/Market_Notice_22-01.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `d8e683ec405f991f107814bfd71b3733936263e9834fd875f465f654e24d3176` |
| `CDE-MN-22-02` | 2022-02-21 .. 2022-02-21 | <https://assets.ctfassets.net/k3n74unfin40/2W6sAOxys14tR9HqrJdn4b/b83a557ad4f3886b9f616188541435e6/Market_Notice_22-02.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `5ea1e7872f16692720cd1ad98e898c94f5e02e3884418653ec1048fe6b5d0db9` |
| `CDE-MN-22-04` | 2022-04-15 .. 2022-04-15 | <https://assets.ctfassets.net/k3n74unfin40/2o0RNydeKJeHydTx6t7pHr/b01e70592a80966724c514479a3c77a1/Market_Notice_22-04-1.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `c1807219193507dae8759a91f93d350b380df9f341068e33b54ccaddf3fd477c` |
| `CDE-MN-22-05` | 2022-05-30 .. 2022-05-30 | <https://assets.ctfassets.net/k3n74unfin40/78Ip0rSxgcXRKuodjWf6Co/ff22d52cae720bf0fc3f8b4bc11d3fd6/Market_Notice_22-05.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `3fb42b97a01ed8b3d1d2ab587abcfe943e0bd2b730fc9d666d391df25fdfd86e` |
| `CDE-MN-22-06` | 2022-06-20 .. 2022-06-20 | <https://assets.ctfassets.net/k3n74unfin40/1AF9j5X7IGcMNTzYbYjEr8/e0c532ce277200a7dd667433cd56c7c1/Market_Notice_22-06.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `1e7bb387263b0d13e9676e92ec2dea93c4dd2d7b4e638db49797142492a2d97f` |
| `CDE-MN-22-07` | 2022-07-04 .. 2022-07-04 | <https://assets.ctfassets.net/k3n74unfin40/4wYR4rvG3WqUT3wX7xpYK0/1fcb914490242560a6e96686c103c56c/Market_Notice__22-07__.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `e9662aff64a82fbbddaf975db72039ac2b249ee7473f41dcd88764283bb434b8` |
| `CDE-MN-22-08` | 2022-09-05 .. 2022-09-05 | <https://assets.ctfassets.net/k3n74unfin40/5kTsBSbrdFquUSRaE0Y3Bu/9338b85c0c15cab3b99969b5f08e77a6/Market_Notice_22-08.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `a64f6953582926df8209a487d3bfda7bc3786179744a19025bd00013c88ef825` |
| `CDE-MN-22-11` | 2022-12-26 .. 2022-12-26 | <https://assets.ctfassets.net/k3n74unfin40/1bcPFyFDQbRNqR6RhKwdX3/744286f7573b8b1b043a919670d70641/Market_Notice__22-11.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `b4981e4fe3c6d388612716b1c72721ff5870825f867b67e75d8f3c9e036f8927` |
| `CDE-MN-23-01` | 2023-01-02 .. 2023-01-02 | <https://assets.ctfassets.net/k3n74unfin40/4Kwy5eQqAODwNauwpzOy5Q/ac41fe91f469a2ce779319d3f3e4b19f/Market_Notice_23-01.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `e5057eb09b731a68839253744028d6040dedaf5e7fc70d9b7a6b29c5b23accd5` |
| `CDE-MN-23-02` | 2023-01-16 .. 2023-01-16 | <https://assets.ctfassets.net/k3n74unfin40/3HeoJwlxc8HjhN6SLYjqKy/2a120c0ee39ad4ec05e09d1a70defc93/Market_Notice_23-02.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `ecd6968cb969aa0294585a9ec7fd08eac2b46a8a73057bb879fddd045509c55c` |
| `CDE-MN-23-03` | 2023-02-20 .. 2023-02-20 | <https://assets.ctfassets.net/k3n74unfin40/TB4RZvutilimzGnn3KZiu/c5b8b6c9bc19810379f77d53e48998b0/Market_Notice_23-03.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `44b6dfdd9203d303d79bf4c5330ffa424bd6e79511bbdb9f92e09c1c14c2d349` |
| `CDE-MN-23-07` | 2023-04-07 .. 2023-04-07 | <https://assets.ctfassets.net/k3n74unfin40/3FPP5Zka1eTdppqoYhUZrs/66f61225d7890421b8718b19ed7f7155/Market_Notice_23-07.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `c01b86456bc364bda6376714b84f1ad8c688cdc106afcd6b1cf0bde4b8a206ee` |
| `CDE-MN-23-09` | 2023-05-29 .. 2023-05-29 | <https://assets.ctfassets.net/k3n74unfin40/5u2uRMkdHX3Ugj6g4uhc0y/a1646aa1344490307dce4b003e454f1f/Market_Notice_23-09.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `cef3d02dfb08659cac3e71731ab5d60ec1b5a4aca78ec8373b9497b20ffce9a9` |
| `CDE-MN-23-10` | 2023-06-19 .. 2023-06-19 | <https://assets.ctfassets.net/k3n74unfin40/6MOugUw3S4bMDnOcve6sgP/441982361827158977c87d8c4059ebda/Market_Notice_23-10.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `7424b3e500c74135226622581cc747d002fb26e57cab24b8bbd8517255f8cf5d` |
| `CDE-MN-23-11` | 2023-07-04 .. 2023-07-04 | <https://assets.ctfassets.net/k3n74unfin40/2VBzXQYE9eXPjNDoul0lTC/bdeb4b8493b91c1793d6536258d83a22/Market_Notice_23-11.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `65c59d6d37f028c1bb43dba87778b62b09f9fa99d80367c9ecd34b2cf4b2c984` |
| `CDE-MN-23-13` | 2023-09-04 .. 2023-09-04 | <https://assets.ctfassets.net/k3n74unfin40/1bYBIHxporz5fEvaUrQbRq/cf93dfb37ea24423a38242035643fb6b/Market_Notice_23-13.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `e6ee3bde85e13c35c8a117219820d672ad18aa969baa839d37ecaa67115a4f6b` |
| `CDE-MN-23-16` | 2023-11-23 .. 2023-11-24 | <https://assets.ctfassets.net/k3n74unfin40/o77I9xXmB5oKk1iqS7a2E/921a498e23a9abd48c5ea8d236508e35/Market_Notice_23-16_.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `0480b2b4c3f2aae413886246c02c8d593f22605ff11d3620e284e35dc931e3e2` |
| `CDE-MN-23-19` | 2023-12-25 .. 2023-12-25 | <https://assets.ctfassets.net/k3n74unfin40/3AbzZqebgUWjKmcpFuXHHL/d5d6d0dcfa1b822da19ca0662527b3da/Market_Notice_23-19.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `ffd455d5e97d4c3ae179e2c923f7c14c73bbab502f6399fe93de701a852bc0c0` |
| `CDE-MN-23-20` | 2024-01-01 .. 2024-01-01 | <https://assets.ctfassets.net/k3n74unfin40/2z8C92dcb4Xr5vJlMhBN7O/d9842fb6981e0378554fe4c8a4f6395e/Market_Notice_23-20.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `757166da5be7cd12e458d589ee782acd4a3824a5b35334f023e1a7bf2fe8ad35` |
| `CDE-MN-24-01` | 2024-01-15 .. 2024-01-15 | <https://assets.ctfassets.net/k3n74unfin40/5vsfhWqUY3CvI6jHSRo69u/046ee817dac781c70d55c8fb2bea1178/Market_Notice_24-01.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `793ebdad7cc4aca12c1a7a36a7da2257f7b4754b4697c8484447e97836ccde9d` |
| `CDE-MN-24-02` | 2024-02-19 .. 2024-02-19 | <https://assets.ctfassets.net/k3n74unfin40/3rVNx1qvDfkqrk3C1AApvg/4eb2f5edb5db91258bf30950aebd210b/Market_Notice_24-02__Presidents-_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `a6c9ae9deb9b0b6dbec6fb83256fcf6e7b4add00a71aed96b91d5f8f6169800e` |
| `CDE-MN-24-04` | 2024-03-29 .. 2024-03-29 | <https://assets.ctfassets.net/k3n74unfin40/3mCWZ94h0Md4NUTgwUIGyd/bacf10959ef4a75deb51a9e492f4f3c9/Market_Notice_24-04.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `c03e8e5bef2d017bd3b71d63077b5324e059db0c742e3975824f4925c8bd6041` |
| `CDE-MN-24-09` | 2024-05-27 .. 2024-05-27 | <https://assets.ctfassets.net/k3n74unfin40/1DNtOMWU6jTujck9FuQvW2/d7389961e4a1d0225cb3616a6956d264/Market_Notice_24-09__Memorial_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `f3547bfed329242b5939836dc4b992aac79ff6309f94bd989ab7809799f7331b` |
| `CDE-MN-24-12` | 2024-06-19 .. 2024-06-19 | <https://assets.ctfassets.net/k3n74unfin40/3qWRHv5qyUppIBwZXGdAAs/108f4e2cb2379887811a5a9dbdbb59ab/Market_Notice_24-12__Juneteenth.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `fe2a89a8a4aae9372f0d4fd410a62f345d43bfb630abfe931c51b6c858674b20` |
| `CDE-MN-24-13` | 2024-07-04 .. 2024-07-04 | <https://assets.ctfassets.net/k3n74unfin40/mBPAEFh6TJB3oEtUjI70F/65936d9de4dd1255965c70b3330a49a4/Market_Notice_24-13__Independence_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `abf2c18aecc0e8ed381c8579e730f6d9d63255e9dff0db695719303f5d3ee002` |
| `CDE-MN-24-16` | 2024-09-02 .. 2024-09-02 | <https://assets.ctfassets.net/k3n74unfin40/7gKjRY61IbchrmbIkFUWUG/935416c088fe48f01845b56d6615bdd9/Market_Notice_24-16__Labor_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `0b39ec30c81ce2eeecb7d387850d354eca6d17b1db548a8c19a2e6845b414e44` |
| `CDE-MN-24-21` | 2024-11-28 .. 2024-11-29 | <https://assets.ctfassets.net/k3n74unfin40/5LqbVzBHS4xEypz6J5M4s4/0b107fb67289db11819d88acdb420421/Market_Notice_24-21_Thanksgiving.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `4cecb30797437bc88ecdab2e92c271093c38096d77ce83b7f56cfa3db42e61ff` |
| `CDE-MN-24-23` | 2024-12-24 .. 2024-12-25 | <https://assets.ctfassets.net/k3n74unfin40/4M0jGaNd1zO9eeamF3LLyg/01bdbe21710c7cf6283447107337e02f/Market_Notice_24-23_Christmas.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `afe928a517ff00149b5281a794c28eb740d6bbd3b044c4dc77ff605918cce4c2` |
| `CDE-MN-24-25` | 2025-01-01 .. 2025-01-01 | <https://assets.ctfassets.net/k3n74unfin40/2vlwxnd4tklT8Nk5wkZ0M9/5a38c34116702fa7e691fdcfcbe6d989/Market_Notice_24-25_New_Years_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `41b602c904f69adbea9ec6c30074938b87de9a431b9110285c4d28af761c474a` |
| `CDE-MN-24-26` | n/a | <https://assets.ctfassets.net/k3n74unfin40/9OQS9VAhJ2ivUiXjnNM4J/d817c78546bcda19b3daa6163d39e73e/Market_Notice_24-26_Early_Close_on_Dec-24.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `cc365da86ef0af2ce43819208b7c3daff26f070319ca777d0cd71d6c8f66a355` |
| `CDE-MN-26-44` | 2026-12-24 .. 2026-12-28 (superseded for 24x7 by `26-44.1`; 23x5 identical) | <https://assets.ctfassets.net/k3n74unfin40/3KwH2c6AS9YDvASBp0StOf/01d2d0a265b4eab4bdc158f9aa658a8d/Market_Notice_26-44_2026_Christmas.pdf> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/coinbase_derivatives/`) | T1 | `2a17a4c53d3f9915bb7275f0f6bd8b0452ff2c363174d1e4dbc5bbfa33a017ef` |
| `CDE-MN-26-44.1` | 2026-12-24 .. 2026-12-28 | <https://assets.ctfassets.net/k3n74unfin40/2m2NQ1fLXcurOCPqnvvtMS/1b0d2ce2bd37899ab2d850e8e5526d0c/Market_Notice_26-44.1_Updated_2026_Christmas_Schedule.pdf> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/coinbase_derivatives/`) | T1 | `500223c1922293883f283d38a3bca040f37e6c44589787df8b4c978a9f5ec7b5` |
| `CDE-R2026-41` | n/a (conditional `NOL` move to 24x7 on or after `2026-06-29`) | <https://assets.ctfassets.net/k3n74unfin40/3o581mcZxqjNLtYDgO2G4A/e685b4361c526e721ae2c04c6241fe27/2026-41_Modifications_to_Trading_Hours__NOL_.docx.pdf> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/coinbase_derivatives/`) | T1 | `a0e5f2d7f152dd591739905909cdd48685324f08bcaef033091ac8c2f6a2c61c` |
| `CDE-MN-24-27` | n/a | <https://assets.ctfassets.net/k3n74unfin40/6bdOsBLIXmHyAM5HcQs6ep/56d02a0085be8b8da4696bc655e83fd3/Market_Notice_24-27_U.S._National_Day_of_Mourning.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `7cadc40b10df7ab2eece838b9d45536a2eef7bebe3d56cb29070d079d0dcd809` |
| `CDE-MN-25-01` | 2025-01-20 .. 2025-01-20 | <https://assets.ctfassets.net/k3n74unfin40/1CkT7Lv5cA2G7jN6b3TGxK/9b21090199763c2c81c5726f76ec4b87/Market_Notice_25-01__MLK.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `6250247db03bc5c595a894bf60d2e1e931ce5dde5add6205ffd5fa70a08cd507` |
| `CDE-MN-25-03` | 2025-02-17 .. 2025-02-17 | <https://assets.ctfassets.net/k3n74unfin40/HRCLVTq5c3Aymj34wr885/434e11816f4537e6de3b384cd51637c8/Market_Notice_25-03__Presidents-_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `ee52b39083b6ea106efa5785053ff0143adab94232f157d5e1bc7c118b077080` |
| `CDE-MN-25-15` | 2025-04-18 .. 2025-04-18 | <https://assets.ctfassets.net/k3n74unfin40/52cGUHIs2GVIWyBF2aDrfF/83161f6ad1317cca4f1be654151d40de/25-15__Good_Friday.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `a2cd1b6dc73761ac357b4f3f6cca2166396652ee67ca5c65c628f3801f68e8aa` |
| `CDE-MN-25-18` | 2025-05-26 .. 2025-05-26 | <https://assets.ctfassets.net/k3n74unfin40/2fPRQKeU5nkKOvK26l8Asc/2a7af5c5893a58a2f3013065a54a3572/Market_Notice_25-18__Memorial_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `da63c79eb196850a5e09c034dc6716507dfceb6d1f27af13206727b19ce3325b` |
| `CDE-MN-25-20` | 2025-06-19 .. 2025-06-19 | <https://assets.ctfassets.net/k3n74unfin40/2kXyopqCU858pWtLcDjuWJ/6e42751bff50238b748ff7bb9a7286d4/Market_Notice_25-20__Juneteenth.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `83a2ede3216fc304bbdd4766982b0c609864cd288ba69d496ca0db3caad94fff` |
| `CDE-MN-25-21` | 2025-07-04 .. 2025-07-04 | <https://assets.ctfassets.net/k3n74unfin40/2kaf1nLCbdKjY27wP3alhw/130dc3c520c16d33d5180f64b928854f/Market_Notice_25-21__Independence_Day_Holiday.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `6dcb0d5224654bee8f90849c424c5dde88b1ab5c6cffc932a7082924e614b364` |
| `CDE-MN-25-29` | 2025-09-01 .. 2025-09-01 | <https://assets.ctfassets.net/k3n74unfin40/7ojwVPGtodkdB4iZANQFKu/5c72b3329776b53973cb00d115eb2f58/CDE_Market_Notice_25-29_Labor_Day_Holiday.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `9fc3dd980675d0fadfa44502f054bb58dacc7450a8f61f4a0efd60647688d219` |
| `CDE-MN-25-37` | 2025-11-27 .. 2025-11-28 | <https://assets.ctfassets.net/k3n74unfin40/6ZRvjcwtmiDg4i46Dl35SP/527990b1872111261a81a77bc2f18377/Market_Notice_25-37__Thanksgiving_Schedule.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `3826ec0405ed0398ed31cb2523b7dc9d315f6443bdcd3454af97d602c61a46c7` |
| `CDE-MN-25-41` | 2025-12-24 .. 2025-12-25 | <https://assets.ctfassets.net/k3n74unfin40/1Dh6mmmzrARNnjQcFy5lob/ce2f407a6c1d9291cf204b1b65e3a35c/Market_Notice_25-41__Christmas.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `d8097f3af89a2702fc2f97f46bba8185e92eb4c4630a9ae066020979033b56d9` |
| `CDE-MN-25-42` | 2026-01-01 .. 2026-01-01 | <https://assets.ctfassets.net/k3n74unfin40/46Q4yxPzeFtSLYsDm4hz6C/f586118d66500c05dddcacceac04be97/Market_Notice_25-42_New_Years_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `ac81272ecfc006a634cf855723f8a6d6875476555427d8612d90761172c12b0e` |
| `CDE-MN-26-01` | 2026-01-19 .. 2026-01-19 | <https://images.ctfassets.net/k3n74unfin40/jJEoZRkAZ0JlPC3UcJ2CL/d71ac89c5cd10783b9a7e11f449d1424/Market_Notice_26-01_MLK_Holiday.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `d4b206391f70a015002af78c04c46bdce0ed08f87005b5b8e383cc7c5cd01f38` |
| `CDE-MN-26-05` | 2026-02-16 .. 2026-02-16 | <https://assets.ctfassets.net/k3n74unfin40/46lI9u5Ahz4bX22aj4H29u/025010e407b86208a1442f4c6967f2a6/Market_Notice_26-05_Presidents-_Day_Holiday.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `9cc8ffb0b88a2a007d31243cd27ffc5c696585ddba8ec06ca562e63c1a448c34` |
| `CDE-MN-26-12` | 2026-04-03 .. 2026-04-03 | <https://assets.ctfassets.net/k3n74unfin40/6DezMFxYrU5eD4x51kbfEv/914143ffbf3349e88befe96d5c2e35cc/CDE_Market_Notice_26-12_Good_Friday_Holiday.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `3226ba73e92d91f252e8c163d49f9b329567c77f701dfba6a7f85413a25de150` |
| `CDE-MN-26-23` | 2026-05-25 .. 2026-05-25 | <https://assets.ctfassets.net/k3n74unfin40/6NUx3bRH0pdR2mSYCSW0pD/9cb91cc5b9165e39079e17fac0a03f8f/CDE_Market_Notice_26-23_2026_Memorial_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `b41bc8ee48084084fe5dbe8ac77be1f98688fad1b4b5a134d4fa6cd79f5c0869` |
| `CDE-MN-26-27` | n/a | <https://assets.ctfassets.net/k3n74unfin40/sISYGuk6L7FuXllMBlsIY/1d17b56138c2b6907e4cd02d07f7239b/CDE_Market_Notice_26-27_2026_Juneteenth_Schedule.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `e13cb644cebef3c851e83c14132860c8b6abc9b026a0dd23b36c5b55ae072b79` |
| `CDE-MN-26-27.1` | 2026-06-19 .. 2026-06-19 | <https://assets.ctfassets.net/k3n74unfin40/4Vy8yQyOCHG8dWW20SjNTU/033e076b88302e28249198bd72b518b5/CDE_Market_Notice_26-27.1_Amendment_to_26.27_2026_Juneteenth_Schedule_for_Gold_Silver_24x7.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `c141366e2f50eeacfd26def14e0ad6a9de448b0f319d79a5007933769881c10f` |
| `CDE-MN-26-29` | 2026-07-03 .. 2026-07-03 | <https://assets.ctfassets.net/k3n74unfin40/70J0u2Lv7TOspmrGMI30QI/95ee852baac3d551aabe41acb334837d/CDE_Market_Notice_26-29__2026_Independence_Day_Schedule.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `481e0f35da824519f4046129cc66142ae004b90fe19b2749b2073f8b89dea736` |
| `CDE-MN-26-36` | 2026-09-07 .. 2026-09-07 | <https://assets.ctfassets.net/k3n74unfin40/3QC7hwlE6hRHicbNapLlWn/e36b89318d9dbcfc17c931f70912e4c4/Market_Notice_26-36__2026_Labor_Day.pdf> | retrieved 2026-09-19 02:02-02:45 UTC (live) | T1 | `c21dc783a6e6c560540126a30572e932654d8531f4e7225f0b3221514116616d` |
| `CDE-MN-26-37` | n/a | <https://assets.ctfassets.net/k3n74unfin40/6cvYvCxcHFMAGEjOM1Cfoy/3830c45e49154425f5c14ffc1b24c0bb/CDE_Market_Notice_26-37_Q4_2026_Quarterly_Maintenance_Window___FIA_DR_Testing.pdf> | retrieved 2026-11-18 08:48 UTC (live) | T1 | `97f2d841c43239aba313f7a4c594381767ffb759ee0a2bcc869c1de80f869754` |
| `CDE-MN-26-38` | n/a | <https://assets.ctfassets.net/k3n74unfin40/2sRoZMeIy9pkFuSqCO2hTD/504ebb20d57091e0795bcb74630bbfd7/CDE_Market_Notice_26-38_Perp_Style_Futures_Expiry_Change.pdf> | retrieved 2026-11-18 08:48 UTC (live) | T1 | `a73215ef95477238e79c6bf04a428c69ab3a9bc15687afa631819dbd41869d8e` |
| `CDE-MN-26-39` | n/a | <https://assets.ctfassets.net/k3n74unfin40/3hHvaXDpBYPl0tU9saI05D/14f5318561aac87c31ea1eda3eeeee92/CDE_Market_Notice_26-39_Single_Stock_Perpetual_Futures.pdf> | retrieved 2026-11-18 08:48 UTC (live) | T1 | `087febbcc3d3ccce88e091a5cc8864b418b8d7e057324bd134f296d0aae741b3` |
| `CDE-MN-26-40` | n/a | <https://assets.ctfassets.net/k3n74unfin40/3B4vmLmGERXDxO5qegRqsF/666b45f07105724e19a7e30adfe7cb37/9a251f3f-921e-42a7-b516-81e2ed4a87cf.pdf> | retrieved 2026-11-18 08:48 UTC (live) | T1 | `9c872f322f194925f29ed9c2bedbd29b962157b59ba4cc50140d1a5abf92bf43` |
| `CDE-MN-26-40.1` | n/a | <https://assets.ctfassets.net/k3n74unfin40/12446Fbkb979ABegaKd3A5/ed18e15fd1630b815612eafc2b707b1f/456e7f48-590d-445b-aa34-a8b43e58e435.pdf> | retrieved 2026-11-18 08:48 UTC (live) | T1 | `230533aab8d077bb89d542f9ba8f7804378edb57da42124a6bce4302d528c964` |
| `CDE-MN-26-41` | 2026-11-26 .. 2026-11-27 | <https://assets.ctfassets.net/k3n74unfin40/6mrPgfFMekNod6VM9XYhXe/edb6b7ccd00a0e13dc6f5868d956de2e/Market_Notice_26-41_2026_Thanksgiving.pdf> | retrieved 2026-11-18 08:46 UTC (live) | T1 | `1b679f80bb7592f059e574e21894b76fd2dbd6c6638b402bec36c36d307065b6` |
| `CDE-MN-26-45` | 2026-12-31 .. 2027-01-04 | <https://assets.ctfassets.net/k3n74unfin40/2DMTe5CVsh9r8hc0TeyutV/baa9c6da42a9a5b2eb990f59ec8e6f3f/Market_Notice_26-45_2027_New_Year-s_Day.pdf> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/coinbase_derivatives/CDE-MN-26-45.pdf`) | T1 | `9c42b8ffd902299e6a191115e024783cd2cc9524c6b9e8f47a6835a09c974aa5` |
| `CDE-NOTICES-INDEX-2026-12-27` | 2026-12-27 listing | <https://www.coinbase.com/derivatives/market-notices> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/coinbase_derivatives/notices.html`) | T1 | `6f4fecf9efa5611c2187aeb44b70dfd3bc00aec90b815aaba0ca17dd8f40aa3a` |
| `CDE-NOTICES-INDEX-2026-09-19` | 2021-06-01 .. 2026-09-10 | <https://www.coinbase.com/derivatives/market-notices> | retrieved 2026-09-19 02:02 UTC via the public reader (direct coinbase.com returns 403); raw bytes `cde_market_notices_raw.html`, sha256 `54816ca2d73db15058f89afecb88861b13fe7f16c2a22bcc3092cc4ddc5d0dbc` | T1 | `54816ca2d73db15058f89afecb88861b13fe7f16c2a22bcc3092cc4ddc5d0dbc` |
| `CDE-NOTICES-INDEX-2026-11-18` | 2021-06-01 .. 2026-11-18 | <https://www.coinbase.com/derivatives/market-notices> | retrieved 2026-11-18 08:44 UTC direct with `curl --http1.1` and a Windows Chrome User-Agent, which answered HTTP 200 — the first session where the listing needed neither the public reader nor an archive; raw bytes `cde_market_notices_raw_20261118.html`, sha256 `0e654dc1f206c1063c9832a467851eb790361f4cfd34b2bdb8cb24b5f3ddffdc`, source of every `assets.ctfassets.net` address the 2026-11-18 rows above resolve | T1 | `0e654dc1f206c1063c9832a467851eb790361f4cfd34b2bdb8cb24b5f3ddffdc` |

All bytes are in the research store with a URL, UTC retrieval time and sha256 per artifact in the
owning directory's `INDEX.md`: the 2021-2026 notices under `holidays/raw/cde-2021-2025/` (the
operator statements behind every row through 2026-09-07 are the `OPS` literal in that directory's
`build_block.py`, and the verified result is `holidays/cde-2021-2026.json`), the 2026-09-26
published-future refresh under `holidays/raw/cde-2026-2027/`, and the 2026-11-18 retrieval of
notice 26-41 and its five sibling notices under `holidays/raw/cde-thanksgiving-2026/`.

### 2021

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2021-07-05 | closed | `Markets will be closed from 16:00 CT Friday, July 2nd` | `CDE-MN-21-03` | T1 | Monday 7/5 is the observed holiday the notice's subject names; markets are closed from 16:00 CT the preceding Friday to 17:00 CT that Monday, and the Monday-evening session that follows belongs to the next trade date |
| 2021-09-06 | closed | `Markets will be closed from 16:00 CT Friday, September 2nd` | `CDE-MN-21-04` | T1 | Monday 9/6 is the observed holiday the notice's subject names; markets are closed from 16:00 CT the preceding Friday to 17:00 CT that Monday, and the Monday-evening session that follows belongs to the next trade date |
| 2021-11-25 | closed | Energy Products `Closed for holiday`; Equity Products `Closed for holiday` | `CDE-MN-21-06` | T1 | CDE's own Trade Date column names Thursday 11/25; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2021-11-26 | early close | Equity Products `11/26 12:15 CT`; Energy Products `11/26 12:45 CT` | `CDE-MN-21-06` | T1 | CDE's own Trade Date column names Friday 11/26; the venue row takes the earliest close among the groups on the 23x5 grid (Energy Products, Equity Products), so it never reports a window in which no product prints |
| 2021-12-24 | closed | Energy Products `Closed for holiday`; Equity Products `Closed for holiday` | `CDE-MN-21-07` | T1 | CDE's own Trade Date column names Friday 12/24; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |

### 2022

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2022-01-17 | closed | Equity Products `Closed for holiday` | `CDE-MN-22-01` | T1 | CDE's own Trade Date column names Monday 1/17; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2022-02-21 | closed | Equity Products `Closed for holiday` | `CDE-MN-22-02` | T1 | CDE's own Trade Date column names Monday 2/21; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2022-04-15 | closed | Equity Products `Closed for holiday` | `CDE-MN-22-04` | T1 | CDE's own Trade Date column names Friday 4/15; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2022-05-30 | closed | Equity Products `Closed for holiday` | `CDE-MN-22-05` | T1 | CDE's own Trade Date column names Monday 5/30; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2022-06-20 | closed | Equity Products `Closed for holiday` | `CDE-MN-22-06` | T1 | CDE's own Trade Date column names Monday 6/20; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2022-07-04 | closed | Equity Products `Closed for holiday` | `CDE-MN-22-07` | T1 | CDE's own Trade Date column names Monday 7/4; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2022-09-05 | closed | Crypto Products `Closed for holiday`; Equity Products `Closed for holiday` | `CDE-MN-22-08` | T1 | CDE's own Trade Date column names Monday 9/5; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2022-11-24 | closed | Thanksgiving Day | `CDE-MN-23-16` | T1 | the 2026-10-05 flanking-intersection closure (the maintainer's recurring-arrangement principle, issue 296): the operator declared the arrangement every observed year and both flanking notices state Thursday closed — the row serves that intersection; notice 22-10 governs the date but is unreachable on every channel, so a desk copy replaces nothing here, only sharpens it |
| 2022-11-25 | early close | 12:15 CT (the narrowest sourced Friday instant; Energy's 12:45 is wider) | `CDE-MN-23-16` | T1 | the same closure: Equity 12:15 CT prints in both flanking years (21-06, 23-16); the exact 2022 instant is the disclosed residual a desk copy of notice 22-10 replaces |
| 2022-12-26 | closed | Equity Products `Closed for holiday` | `CDE-MN-22-11` | T1 | CDE's own Trade Date column names Monday 12/26; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |

### 2023

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2023-01-02 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-01` | T1 | CDE's own Trade Date column names Monday 1/2; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2023-01-16 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-02` | T1 | CDE's own Trade Date column names Monday 1/16; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2023-02-20 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-03` | T1 | CDE's own Trade Date column names Monday 2/20; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2023-04-07 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-07` | T1 | CDE's own Trade Date column names Friday 4/7; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2023-05-29 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-09` | T1 | CDE's own Trade Date column names Monday 5/29; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2023-06-19 | closed | Crypto Products prints a full session `06/18 17:00 CT 06/19 16:00 CT` on the same 23x5 clock; Equity Products `Closed for holiday` | `CDE-MN-23-10` | T1 | CDE's own Trade Date column names Monday 6/19; the venue row carries the intersection, so the whole trade date is closed and the session quoted above as printing is withheld |
| 2023-07-04 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-11` | T1 | CDE's own Trade Date column names Tuesday 7/4; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2023-09-04 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-13` | T1 | CDE's own Trade Date column names Monday 9/4; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2023-11-23 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-16` | T1 | CDE's own Trade Date column names Thursday 11/23; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2023-11-24 | early close | Equity Products `11/24 12:15 CT`; Energy Products `11/24 12:45 CT`; Crypto Products `11/24 12:45 CT` | `CDE-MN-23-16` | T1 | CDE's own Trade Date column names Friday 11/24; the venue row takes the earliest close among the groups on the 23x5 grid (Crypto Products, Energy Products, Equity Products), so it never reports a window in which no product prints |
| 2023-12-25 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-19` | T1 | CDE's own Trade Date column names Monday 12/25; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-01-01 | closed | Equity Products `Closed for holiday` | `CDE-MN-23-20` | T1 | CDE's own Trade Date column names Monday 1/1; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2024-01-15 | closed | Crypto Products `Closed for` | `CDE-MN-24-01` | T1 | CDE's own Trade Date column names Monday 1/15; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2024-02-19 | closed | Crypto Products `Closed for` | `CDE-MN-24-02` | T1 | CDE's own Trade Date column names Monday 2/19; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2024-03-29 | closed | Crypto Products `Closed for holiday` | `CDE-MN-24-04` | T1 | CDE's own Trade Date column names Friday 3/29; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2024-05-27 | closed | Crypto Products `Closed for` | `CDE-MN-24-09` | T1 | CDE's own Trade Date column names Monday 5/27; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2024-06-19 | closed | Crypto Products prints a full session `06/18 17:00 CT 06/19 16:00 CT` on the same 23x5 clock; Energy Products `Closed for` | `CDE-MN-24-12` | T1 | CDE's own Trade Date column names Wednesday 6/19; the venue row carries the intersection, so the whole trade date is closed and the session quoted above as printing is withheld |
| 2024-07-04 | closed | Energy Products `Closed for` | `CDE-MN-24-13` | T1 | CDE's own Trade Date column names Thursday 7/4; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2024-09-02 | closed | Energy Products `Closed for` | `CDE-MN-24-16` | T1 | CDE's own Trade Date column names Monday 9/2; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2024-11-28 | closed | Energy Products `Closed for` | `CDE-MN-24-21` | T1 | CDE's own Trade Date column names Thursday 11/28; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2024-11-29 | early close | Energy Products `11/29 13:45 CT`; Metal Products `11/29 13:45 CT`; Crypto Products `11/29 13:45 CT` | `CDE-MN-24-21` | T1 | CDE's own Trade Date column names Friday 11/29; the venue row takes the earliest close among the groups on the 23x5 grid (Crypto Products, Energy Products, Metal Products), so it never reports a window in which no product prints |
| 2024-12-24 | early close | Energy Products `12/24 12:45 CT`; Metal Products `12/24 12:45 CT`; Crypto Products trades to 16:00 CT (`12/23 17:00 CT 12/24 16:00 CT`) | `CDE-MN-24-23` | T1 | CDE's own Trade Date column names Tuesday 12/24; the venue row takes the earliest close among the groups on the 23x5 grid (Crypto Products, Energy Products, Metal Products), so it never reports a window in which no product prints |
| 2024-12-25 | closed | Energy Products `Closed for` | `CDE-MN-24-23` | T1 | CDE's own Trade Date column names Wednesday 12/25; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |

### 2025

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | Crypto Products `Closed for holiday` | `CDE-MN-24-25` | T1 | CDE's own Trade Date column names Wednesday 1/1; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2025-01-20 | closed | Energy Products `Closed for` | `CDE-MN-25-01` | T1 | CDE's own Trade Date column names Monday 1/20; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2025-02-17 | closed | Energy Products `Closed for` | `CDE-MN-25-03` | T1 | CDE's own Trade Date column names Monday 2/17; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2025-04-18 | closed | Energy Products `Closed for` | `CDE-MN-25-15` | T1 | CDE's own Trade Date column names Friday 4/18; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2025-05-26 | closed | Energy & Metal `Closed for` | `CDE-MN-25-18` | T1 | CDE's own Trade Date column names Monday 5/26; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2025-06-19 | closed | 23x5 Crypto prints a full session `06/18 17:00 CT 06/19 16:00 CT` on the same 23x5 clock; Energy & Metal `Closed for holiday` | `CDE-MN-25-20` | T1 | CDE's own Trade Date column names Thursday 6/19; the venue row carries the intersection, so the whole trade date is closed and the session quoted above as printing is withheld |
| 2025-07-04 | closed | Energy & Metal `Closed for holiday` | `CDE-MN-25-21` | T1 | CDE's own Trade Date column names Friday 7/4; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2025-09-01 | closed | Energy & Metal `Closed for holiday` | `CDE-MN-25-29` | T1 | CDE's own Trade Date column names Monday 9/1; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2025-11-27 | closed | Energy & Metal `Closed for holiday` | `CDE-MN-25-37` | T1 | CDE's own Trade Date column names Thursday 11/27; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2025-11-28 | early close | Energy & Metal `11/28 13:45 CT`; Equity `11/28 12:15 CT`; 23x5 Crypto trades to 16:00 CT (`11/27 17:00 CT 11/28 16:00 CT`) | `CDE-MN-25-37` | T1 | CDE's own Trade Date column names Friday 11/28; the venue row takes the earliest close among the groups on the 23x5 grid (23x5 Crypto, Energy & Metal, Equity), so it never reports a window in which no product prints |
| 2025-12-24 | early close | Energy & Metal `12/24 12:45 CT`; Equity `12/24 12:15 CT` | `CDE-MN-25-41` | T1 | CDE's own Trade Date column names Wednesday 12/24; the venue row takes the earliest close among the groups on the 23x5 grid (Energy & Metal, Equity), so it never reports a window in which no product prints |
| 2025-12-25 | closed | Energy & Metal `Closed for holiday` | `CDE-MN-25-41` | T1 | CDE's own Trade Date column names Thursday 12/25; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | Energy & Metal `Closed for holiday` | `CDE-MN-25-42` | T1 | CDE's own Trade Date column names Thursday 1/1; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2026-01-19 | closed | Energy, Metal & Equity `Closed for holiday` | `CDE-MN-26-01` | T1 | CDE's own Trade Date column names Monday 1/19; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2026-02-16 | closed | Energy, Metal & Equity `Closed for holiday` | `CDE-MN-26-05` | T1 | CDE's own Trade Date column names Monday 2/16; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2026-04-03 | closed | Energy, Metal & Equity `Closed for holiday` | `CDE-MN-26-12` | T1 | CDE's own Trade Date column names Friday 4/3; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2026-05-25 | closed | Energy, Metal & Equity `Closed for holiday` | `CDE-MN-26-23` | T1 | CDE's own Trade Date column names Monday 5/25; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2026-06-19 | closed | 23x5 Products `Closed for holiday` | `CDE-MN-26-27.1` | T1 | CDE's own Trade Date column names Friday 6/19; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2026-07-03 | closed | 23x5 Products `Closed for holiday` | `CDE-MN-26-29` | T1 | CDE's own Trade Date column names Friday 7/3; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2026-09-07 | closed | 23x5 Products `Closed for holiday` | `CDE-MN-26-36` | T1 | CDE's own Trade Date column names Monday 9/7; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text |
| 2026-11-26 | closed | Energy, Copper & Platinum `Closed for holiday`; Equity `Closed for holiday` | `CDE-MN-26-41` | T1 | CDE's own Trade Date column names Thursday 11/26; the venue row carries the intersection, so the whole trade date is closed, its OPEN and CLOSE cells printing the quoted text; the off-grid `24x7 Crypto, Gold & Silver` row prints `See Friday` for the date and the off-grid Equity Index PSF row prints `Closed for holiday` beside it, neither claiming a row |
| 2026-11-27 | early close | Equity `11/27 12:00 CT`; Energy, Copper & Platinum `11/27 13:45 CT` | `CDE-MN-26-41` | T1 | CDE's own Trade Date column names Friday 11/27; the venue row takes the earliest close among the groups on the 23x5 grid (Energy, Copper & Platinum, Equity), so it never reports a window in which no product prints; the notice prose dates the trade date's commencement at Thursday 11/26 17:00 CT for these groups (`11/26 17:00 CT` in the Friday OPEN/START cells) and the settlements section states `Equity products will settle at 12:00 CT`, corroborating the grid |
| 2026-12-24 | early close | Equity `12/24 12:00 CT`; Energy, Copper & Platinum `12/24 12:45 CT` | `CDE-MN-26-44.1` | T1 | CDE's own Trade Date column names Thursday 12/24; both 23x5 groups open `12/23 17:00 CT`; the venue row takes the earliest on-grid close (Equity `12:00 CT`), and 26-44.1 amends 26-44 for 24x7-enabled firms only while leaving the 23x5 grid identical |
| 2026-12-25 | closed | Energy, Copper & Platinum `Closed for holiday`; Equity `Closed for holiday` | `CDE-MN-26-44.1` | T1 | CDE's own Trade Date column names Friday 12/25; both 23x5 groups print `Closed for holiday`; Monday 2026-12-28 is audited normal (`12/27 17:00 CT` – `12/28 16:00 CT` for both 23x5 groups) and carries no row |

### 2027

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | Energy, Copper & Platinum and Equity both print `Closed for holiday` | `CDE-MN-26-45` | T1 | Page 1, Hours of Operation, Friday 1/1. The closure removes the Thursday evening queue and matching session for this trade date. |

Both groups show the usual Thursday trade date from `12/30 17:00 CT` to
`12/31 16:00 CT` and Monday from `1/3 17:00 CT` to `1/4 16:00 CT`. Neither
date needs a row. The standing 16:50 CT pre-open applies on Sunday.
The separate 19:00 CT Sunday openings apply to Equity Index PSF and
Single Stock Perpetual Futures. The Thursday 16:00–17:00 CT maintenance
window and Thursday 17:00 CT roll into Monday apply to the 24x7 crypto,
gold and silver products.

### Notice 26-41 verbatim

Retrieved 2026-11-18 08:46 UTC
(`holidays/raw/cde-thanksgiving-2026/pdf/CDE_Market_Notice_26-41_2026_Thanksgiving.pdf`, sha256
`1b679f80bb7592f059e574e21894b76fd2dbd6c6638b402bec36c36d307065b6`). Header: `Notice: 26-41`,
`Date: 11/17/2026`, `Subject: Coinbase Derivatives 2026 Thanksgiving Schedule`. The load-bearing
prose, from the notice body:

> In observance of Thanksgiving, the November 26, 2026 trading session will be closed for select
> Coinbase Derivatives, LLC products.
>
> For enabled firms, 24x7 Products will remain open throughout the holiday. Friday, November 27,
> 2026 trade date will commence on Wednesday, November 25, 2026, at 16:00 CT.
>
> For Equity Index Perp Style Futures (AIP, CHN, DEF, TEK, US5), the Friday, November 27, 2026
> trade date will commence on Thursday, November 26, 2026, at 19:00 CT.

and the Hours of Operation grid, verbatim, one line per product group with the OPEN/START and
CLOSE/ROLL cells for the Wednesday 11/25, Thursday 11/26 and Friday 11/27 trade-date columns:

- `Energy, Copper & Platinum` — Wednesday `11/24 17:00 CT` / `11/25 16:00 CT`; Thursday `Closed
  for holiday`; Friday `11/26 17:00 CT` / `11/27 13:45 CT`
- `Equity` — Wednesday `11/24 17:00 CT` / `11/25 16:00 CT`; Thursday `Closed for holiday`; Friday
  `11/26 17:00 CT` / `11/27 12:00 CT`
- `Equity Index PSF` — Wednesday `11/24 16:00 CT` / `11/25 16:00 CT`; Thursday `Closed for
  holiday`; Friday `11/26 19:00 CT` / `11/27 12:00 CT`
- `24x7 Crypto, Gold & Silver` — Wednesday `11/24 16:00 CT` / `11/25 16:00 CT`; Thursday `See
  Friday`; Friday `11/25 16:00 CT` / `11/27 16:00 CT`

and the settlements section, verbatim, where it bears on the grid:

> Trade date Friday, November 27, 2026
>
> - Equity products will settle at 12:00 CT
> - Energy products will settle early at 13:45 CT
> - All other products will settle at their regular times

The two rows the module ships read the groups on the venue's 23x5 grid (`Energy, Copper &
Platinum`, `Equity`) off that grid: Thursday closed under both, Friday early-closed at the
earliest on-grid close, 12:00 CT. The notice prints **12:00**, not the 12:15 CT the 2021-2025
Thanksgiving notices printed for Equity; the instant was verified against the PDF bytes — "12:00"
occurs three times (the Equity grid cell, the Equity Index PSF cell and the settlements line)
and "12:15" does not occur at all. The `Equity Index PSF` row is the 24x5 perp-style tier that
claims no key and adds no row (its Wednesday cells open at 16:00 CT, the 24x5 shape, not the
23x5 17:00), and the `24x7 Crypto, Gold & Silver` row's Friday cell opens at `11/25 16:00 CT`,
the 24x7 commencement the second prose paragraph states.

### Gaps and residual risks, 2021-2026

- **Notice 24-12 is headed "IN DRAFT".** It is the only notice in the corpus whose own
  published PDF carries that watermark, and it is the notice behind trade date 2024-06-19. The
  operator lists it at T1 with a posted date of 06/05/2024 and its grid is unambiguous, and a
  closure shipped in error errs toward closed rather than toward reporting a window in which no
  product traded, so the row stands. Residual risk: a later final revision is not held. Closing
  condition: a non-draft copy of notice 24-12. Tracked as issue #112.

- **Trade dates 2022-11-24 and 2022-11-25 — CLOSED by the flanking intersection (2026-10-05
  UTC; the maintainer's recurring-arrangement principle, #296; #112 closes).** The operator
  declared the Thanksgiving arrangement every observed year — 21-06 (2021), 23-16 (2023),
  24-21 (2024), 25-37 (2025) — and both flanking notices state the same shape: **Thursday
  closed; Friday early-closed with Equity 12:15 CT and Energy 12:45 CT.** The rows ship that
  intersection: 2022-11-24 `Closed`; 2022-11-25 `early_close(12:15 CT)` — the narrowest
  sourced Friday instant, erring closed. The **disclosed residual** is the exact 2022 Friday
  instant and any 2022-specific deviation; a desk copy of notice 22-10 replaces the
  interpolation with exact data as a normal schedule fix. The underlying retrieval record
  (why the notice itself is unreachable) follows and stands.

  The operator's own listing carries notice 22-10, "Market Notice - Thanksgiving Holiday
  Schedule 2022", category Holiday, posted 12/12/2022. Its href points at
  `info.fairx.com/coinbase-derivatives-market-notice-22-10-thanksgiving-holiday-schedule-2022`,
  where the host no longer completes a TLS handshake, and the Wayback Machine holds no capture of
  it: a CDX prefix query over `assets.ctfassets.net/k3n74unfin40*` returns 144 `Market_Notice`
  artifacts spanning ids 21-01 through 26-13, and none of them is 22-10, and a query over `info.fairx.com*`
  returns exactly one unrelated 2022 capture. `Unsourced` clips nothing, so the 23x5 grid applies
  unchanged; the crate simply declines to certify the date. Closing condition: any surviving copy
  of notice 22-10, or a later notice that restates the outgoing 2022 schedule. Tracked as issue
  #112.
  A 2026-10-03 attempt through channels the earlier waves had not tried strengthens the negative
  structurally. The operator's live listing, captured byte-exact through the reader's HTML mode
  (`holidays/raw/cde/recheck-2026-10-03/`), embeds the notice table as the operator's own
  Contentful rich text (its `FairX Market Notices Page (PROD)` document): many notice rows'
  title cells there are hyperlink nodes carrying `assets.ctfassets.net` PDF addresses — 22-11's,
  whose PDF the retrieval saved from the operator's CDN, among them — while **22-10's title
  cell is a plain text node carrying no address at all**; the operator's current CMS holds no
  22-10 asset to link. (Plain-text title cells are common across the table — twenty rows carry
  no title link — so the narrow fact is 22-10's own: no asset, and no restatement anywhere
  else.) Two fresh CDX shapes over
  the whole asset space return no 2022-Thanksgiving artifact under any filename: `.*22-10.*`
  matches only the unrelated regulatory `2022-10E-LMX-Crypto-LMM-Program` document and
  `.*[Tt]hanksgiving.*` matches only 21-06 and 24-21 (artifacts `cdx_ctfassets_*.txt` under
  `holidays/raw/coinbase-derivatives-2022-2024/`). The predecessor channel `trade.ledgerx.com`
  holds seven captures across 2022-2023, all 301 redirects or API endpoints and no announcement
  page (`cdx_trade_ledgerx_*.txt` in the same directory). Two further web searches — the sibling
  notices' distinctive `Hours of Operation` layout strings, and a transparency/annual-report
  shape — surface no copy (ad-hoc queries, not archived). Notice 22-11's own PDF, now retrieved from the operator's CDN
  (`pdf/Market_Notice__22-11.pdf` in the recheck directory), restates only the Christmas 2022
  schedule, so the restatement route is closed as well as the archive route. Closing condition
  unchanged.
  A 2026-10-05 read closes the bridging route. The sibling notices' full texts in the research
  store have been read completely for language that bridges to a default schedule or
  cross-references 22-10 — the holiday family 21-06, 22-07, 22-08, 22-11, 23-16, 24-21, 25-37 and
  the amendment/maintenance notices 26-27.1, 26-33.3, 26-37 — and a corpus-wide phrase scan over
  all 56 stored text dumps (`cde-2021-2025/txt/`, 53 notices, plus the three recheck texts under
  `holidays/raw/cde/recheck-2026-10-03/txt/`) finds no other candidate sentence. The only
  cross-references in the corpus are amendment lineages in the operator's own house words —
  26-27.1's `Amendment: This notice supersedes Market Notice 26-27` and 26-33.3's
  `This notice amends Market Notice 26-33.2 and Market Notice 26-25 (published 05/20/2026).` — so
  22-11, which carries no such sentence, witnesses nothing about 22-10's contents. No sibling
  notice bridges to a standard or default hours document: the nearest sentences point inside the
  same notice or at the separate 24x7 product listing — 23-16's `Please see below description of
  Coinbase Derivatives hours of operations and settlement information.`, 24-21's `Please see the
  table below for the detailed Coinbase Derivatives hours of operation and settlement information
  around the holiday schedule.`, and 25-37's `Additional details on 24x7 hours can be found
  here.` — and every holiday notice is a self-contained three-trade-date grid. The listing's
  posted dates carry no row between 22-08 (11/10/2022) and the 12/12/2022 trio 22-07/22-10/22-11,
  so no maintenance or product-launch notice inside the window could have carried the hours
  instead. The shared template makes 22-10's missing section predictable in form — three trade
  dates, `Closed for holiday` on the Thursday, and in all four observed Thanksgiving years (2021,
  2023, 2024, 2025) the same notice also states the Friday-after early close (21-06: Equity
  `11/26 12:15 CT`, Energy `11/26 12:45 CT`; 23-16: Equity `11/24 12:15 CT`, Crypto and Energy
  `11/24 12:45 CT`; 24-21: all three groups `13:45 CT`; 25-37: Energy & Metal `11/28 13:45 CT`,
  Equity `11/28 12:15 CT`) — but predictable is not evidence
  (LAW-NO-FABRICATED-DATES), and no operator byte states either 2022 date. The desk ask sharpens
  accordingly: a surviving 22-10 almost certainly carries a Friday 11/25 early-close cell beside
  the Thursday closure, so both instants should be requested, not the closure alone.
  A 2026-10-05 sweep exhausted the regulatory and standing-document channels the notice waves had
  not tried (artifacts and `INDEX.md` under `holidays/raw/cde/cftc-2026-10-05/`), all negative.
  The CFTC's DCM rule-filings database, queried for the exchange's organization code `COIN` over
  receipt 2021-06-01..2023-03-31, holds no filing received between 2022-09-02 (the fee-schedule
  weekly notification, #2022-19E) and 2022-12-13 (the LMM and broker-rebate renewals #2022-20E
  and #2022-21E) — a gap the commission's own PDF namespace corroborates: of the 53
  `rule*lmxdcm*.pdf` files the Wayback CDX holds under `cftc.gov/filings/orgrules/`, none is
  dated between `rule090622lmxdcm*` and `rule121422lmxdcm*` — and market notices are not rule
  filings: the 40.6(d) weekly notifications enumerate only that week's rule amendments. The
  rulebook edition in force at the holiday (submission #2022-18E, received 2022-08-25, whose
  cover letter names only the Nano Ether addition and the Rule 1106 hard-fork provision as the
  edition's changes,
  `rule082522lmxdcm002.pdf`, sha256 `06e0193913695a18ee45798590ab8188501b056291afd30d55a3370a5d535d88`)
  defers by its own Rule 503 exactly as the 2020 designation exhibit does — "the Exchange shall
  determine and publish a Notice to Participants listing the Business Days and Holidays of the
  Exchange and the Trading Hours for each Contract" — so the rulebook routes the holiday to the
  very channel that is lost; a text search of both editions for holiday or hours-of-operation
  language finds only that deferral, and neither carries a holiday exhibit or per-product hours
  table. The fee schedule in force at the holiday (filed 2022-09-06, "as of August 23, 2022") and
  the last web-hosted edition (`media.fairx.com`, as of 2022-04-01) state fees only — the string
  "hour" occurs in neither. The products database holds one COIN certification in the window
  (Nano Ether, received 2022-08-25), which states recurring hours, not a holiday arrangement.
  The standing pages are empty too: `help.coinbase.com/derivatives*` first appears in Wayback in
  2024-09 and only as redirects, `coinbasederivatives.com` was a parked 2021 domain, and
  `fairx.io` has been a dead 2017-2020 landing page since 2020. NFA BASIC refused twice (the
  `basic.nfa.org` host does not resolve; the `basicnet` search endpoints return a session-gated
  shell both times) and is a registration and disciplinary database that carries no DCM holiday
  schedules in any case. One extra angle was closed while open: Google indexes `.docx`-titled
  twins of notices 22-08 and 22-09 on the operator's Contentful CDN that no archive holds, but
  three searches surfaced no 22-10 twin (the DuckDuckGo endpoint answered a challenge page and
  Bing ignored the exact phrase — two refusals), and the notices page's own bundle embeds only
  placeholder Contentful tokens, so the space's asset list is not enumerable. Closing condition
  unchanged: any surviving copy of notice 22-10, or a later operator document restating the
  outgoing 2022 Thanksgiving schedule.
- **Trade date 2021-12-31 is carried as audited normal and ships no row.** The operator published
  no notice for it: the 2021 listing runs 21-01 to 21-07 with no gaps, and 21-07 (issued
  2021-12-21, the last 2021 notice) covers Christmas only. New Year's Day 2022 fell on a Saturday
  and the 23x5 grid has no Saturday session. Residual risk: a closure the operator never
  published would be under-reported here.
- **Notice 24-26 keys no row.** "On December 24, 2024, Coinbase Derivatives Crypto Futures markets
  closed early at 14:30 CT due to a technical issue." That is an unplanned venue incident, not a
  published holiday schedule, and it names the crypto tier; trade date 2024-12-24 takes its row
  from notice 24-23, the published Christmas schedule.
- **Notice 24-27 keys no row.** It states that the 2025-01-09 session (a National Day of Mourning)
  "will observe a normal trading day", so 2025-01-09 is an audited-normal date.
- **The half-day rows under-report the later-closing groups.** See the `## Holidays` preamble: the
  venue row carries the earliest instant on 2021-11-26, 2022-11-25, 2023-11-24, 2024-12-24,
  2025-11-28, 2025-12-24, 2026-11-27 and 2026-12-24, eight of the nine early closes. The one
  exception, 2024-11-29, is not a disagreement: all three groups then printed 13:45 CT, so nothing
  is under-reported there. On 2026-11-27 the row carries Equity's 12:00 CT while Energy, Copper &
  Platinum printed 13:45 CT; on 2026-12-24 the row carries Equity's 12:00 CT while Energy, Copper &
  Platinum printed 12:45 CT; the off-grid Equity Index PSF group printed the same 12:00 CT close, and
  the 24x7 tier traded through the holiday to 16:00 CT. A caller trading a group that prints a later
  close on those dates should use its own key; no key is claimed for the 24x7 crypto tier or the
  24x5 equity-index PSF group.
- **Notices 26-37, 26-38, 26-39, 26-40 and 26-40.1 key no row.** All five were retrieved
  2026-11-18 UTC beside 26-41 (`holidays/raw/cde-thanksgiving-2026/`, one quoted line each below)
  so the out-of-scope decision is auditable; none states an arrangement for a trade date on the
  23x5 grid.
  - **26-37** (posted 09/24/2026, effective 2026-10-24) — the Q4 quarterly weekend maintenance
    and FIA DR test: `24x7 Products Transition to CLOSE / Start of Maintenance` at `Oct-24,
    5:00 AM` and `24x7 Products Transition to OPEN / End of Maintenance` at `Oct-24, 2:00 PM`.
    A Saturday, which the 23x5 week (Sunday–Friday) does not contain, and a `24x7 Products`
    window only; the 2026-10-03 re-check below had already recorded it as listed-only.
  - **26-38** (posted 10/19/2026, effective 2026-10-26) — contract-lifecycle data, not a session
    arrangement: `Effective Monday, October 26, 2026 the contracts listed below, currently
    structured as five-year long dated futures, will have their expiration dates removed and
    will become true perpetual futures contracts with no expiration.`
  - **26-39** (posted 11/09/2026, effective 2026-12-13) — a product launch on a new off-grid
    tier: fifty seven (57) Single Stock Perpetual Futures for trade date 2026-12-14, `eligible
    for trading from Sunday 19:00 CT to Friday 16:00 CT`. No `MarketHoursKey` is claimed for
    that tier, and a launch is not a holiday.
  - **26-40** (posted 11/17/2026, effective 2027-01-23) — 2027 quarterly weekend maintenance for
    `24x7 Products`: `Jan-23, 9:00 AM` `24x7 Products Transition to CLOSE / Start of
    Maintenance` through `Jan-23, 12:00 PM` `24x7 Products Transition to OPEN / End of
    Maintenance`, then `Q2: Saturday, April 10, 2027`, `Q3: Saturday, July 24, 2027` and
    `Q4: Saturday, October 23, 2027 (aligned with FIA DR test)`. Saturdays again, 24x7 again.
  - **26-40.1** (posted 11/17/2026, effective 2027-01-23) — `This notice amends Market Notice
    26-40 (published 11/17/2026) to reflect the updated Q1 maintenance window of 7:00 AM –
    10:00 AM CT.` Same 24x7-only, Saturday scope; where the two notices disagree on the Q1
    window the amendment's printed window governs, and neither touches a 23x5 trade date.
  A 24x7 product-family key — deliberately not claimed here — would own every window above.
- **Trade date 2021-09-03 is carried as audited normal.** Notice 21-04 says markets are "closed
  from 16:00 CT Friday, September 2nd", but 2 September 2021 was a Thursday and the Friday before
  Labor Day was the 3rd; the notice's subject ("Labor Day Observed Monday, September 6th, 2021"),
  its reopening sentence and the identical construction in notice 21-03 ("closed from 16:00 CT
  Friday, July 2nd") all place the closure on the Monday. The operator's date is a typo; the
  affected trade date is 2021-09-06, which ships `closed`.
- **The 2026-09-08 onward notices were not retrieved in the original window shipment.** They
  belonged to the published-future refresh, not to this window, whose last row stayed 2026-09-07
  until the 2026-11-18 retrieval of notice 26-41 extended the audited window to 2026-11-27 and the
  2026-12-19 retrieval of notices 26-44 / 26-44.1 extended it to 2026-12-28.
  Re-checked 2026-10-02
  UTC through the exchange's notices listing, rendered through the public reader because the
  direct channel answers HTTP 403 (artifacts and `INDEX-recheck-2026-10-02.md` under
  `holidays/raw/cde/` in the research store): the newest notices are 26-33.3 and 26-37 (both
  posted 09/24/2026) and R2026-62..R2026-64 (09/16-21/2026), all Maintenance/Regulatory, and the
  newest Holiday-category notice remains 26-36 (`2026 Labor Day`, posted 08/25/2026, effective
  09/07/2026), so no holiday arrangement on or after 2026-09-08 has been published and the
  window's end is still the operator's horizon. Re-checked again 2026-10-03 UTC (artifacts and
  `INDEX.md` under `holidays/raw/cde/recheck-2026-10-03/`): the listing answers unchanged — the
  newest notices are still 26-33.3 and 26-37 and the newest Holiday-category notice is still
  26-36 — and the same round **retrieved the two notices every earlier wave had to leave
  listed-only**: the listing read in HTML mode through the public reader (the channel that
  returned Cloudflare 403 on 2026-09-26 answered 200 on 2026-10-03) preserves the notice table's
  `href`s, and the two PDFs it addresses were fetched and saved with their digests. Notice 26-33.3
  keeps the weekly 1-hour Friday maintenance window `(16:00 to 17:00 CT) remains in effect` and
  defers the 24x7 transition without a date (`...will not change to TRUE_24X7 until the
  transition is rescheduled`), so that transition's closing condition becomes the operator's
  rescheduling notice. Notice 26-37 publishes an unconditional arrangement for the 24x7 tier
  only: Saturday 2026-10-24, `24x7 Products Transition to CLOSE` 5:00 AM CT through
  `Transition to OPEN / End of Maintenance` 2:00 PM CT (nine hours, aligned with the FIA DR
  test). The 24x7 tier claims no key and adds no row here, so neither notice changes this table
  and the holiday horizon stays 2026-09-07; per the 2025 pattern (the Thanksgiving notice posted
  10/30, the Christmas notice 11/25) the next expected holiday publication is late October, and
  the listing is re-checked monthly per LAW-WATCH.
  The 2026-11-18 retrieval closed the Thanksgiving part of this gap: notice 26-41 (posted
  11/17/2026, effective 11/26/2026) was fetched direct — `www.coinbase.com` answered the
  Windows-Chrome-UA `--http1.1` request with HTTP 200, the first session where the listing
  needed neither the public reader nor an archive — and its two trade dates are encoded above,
  extending the window to 2026-11-27 (`holidays/raw/cde-thanksgiving-2026/`). The 2026-12-19
  retrieval of notice 26-44 and its amendment 26-44.1 (identical on the 23x5 grid) closed the
  Christmas 2026 part and extended the window to 2026-12-28. The 2026-12-27 retrieval of
  notice 26-45 supplies the New Year schedule through 2027-01-04 (#388).

## Sources

Row review: 2026-09-11 (UTC) is the date the ledger row was last reviewed as a
whole. Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

The documents below stand behind the row and behind the narrative moved below.

- <https://www.cftc.gov/filings/ptc/ptc060421lmxdcm001.pdf> — FairX launch certification #2021-06E, filed 2021-06-04, one of the four that state the 23x5 grid at launch — T1.
- <https://www.cftc.gov/filings/orgrules/rules0416261571.pdf> — Coinbase Derivatives filing #2026-24, which states which products keep the 23x5 grid after the 24x7 move — T1.
- <https://docs.cdp.coinbase.com/derivatives/introduction/market-hours> — the operator's market-hours documentation, the current-schedule entry point and the page that witnesses the 16:50 CT Pre-Open — T1. The page is CDE's "Derivatives Market Hours & 24x7" document, whose own opening sentence dates its content ("Starting May 9, 2025, Coinbase Derivatives, LLC (CDE) will enable 24x7 trading for select cryptocurrency futures products"); under **Regular Market Hours for 23x5 Crypto Products** and again under **Regular Market Hours for Energy and Metals Products** it states "Pre-open quoting begins daily at 4:50 PM CT, 10 minutes before the market opens."
- Research-store artifact `holidays/raw/cfe-eurex-ice-cde-smfe-2026-2027/cde_market_hours.md` — the saved bytes of that page, **captured 2026-09-12 04:23 UTC** (sha256 `ff8cace80f2f6bb9e463c6ac762c8f50f79fa76ce7b205c14e42d29e847d13a5`), carrying both Pre-Open sentences quoted above — T1. This is the earliest capture of the page held in the research store; the "2025 capture" the basis note and the gap bullet refer to is the 2025-dated *content* of this document, not a separately saved 2025 retrieval. No archived 2025 capture is linked, because web.archive.org was unreachable for the whole 2026-09-12 retrieval session (recorded in that task's `INDEX.md`).
- <https://www.coinbase.com/derivatives> — the exchange product directory — T1.
- <https://help.coinbase.com/derivatives/general/market-notices> — the exchange's market notices, the watch channel — T1.
- <https://web.archive.org/web/20210622222253/https://www.fairx.com/> — the 2021-06-22 capture of FairX's homepage banner, naming Monday 2021-06-28 at 09:00 ET and fixing the year — T1 through a verbatim public mirror.
- <https://web.archive.org/web/20210802230534/https://www.fairx.com/> — the 2021-08-02 capture, reporting the venue open — T1 through a verbatim public mirror.
- <https://www.cftc.gov/IndustryOversight/IndustryFilings/TradingOrganizations/43304> — the CFTC DCM record tying FairX, Coinbase Derivatives and the 2023 legal-name change to one contract market — T1.

## Gaps and residual risks

- **order-entry** — the Pre-Open queue's onset is undated. Coinbase Derivatives
  documents a Pre-Open phase from 2021 without a time, and the 16:50 CT start is
  first witnessed in a 2025 capture of the market-hours page, so no artifact
  states when it began. The crate therefore withholds the queue from every dated
  profile and admits it only at the knowledge-bound 2026-09-11 review row. No
  trade can print in the queue, so the gap never touches an executable window.
  Closing condition: a Coinbase Derivatives or FairX artifact that states the
  Pre-Open in session language on a day-level effective date. Served identity,
  so tracked as an issue (LAW-FOLLOW-UPS-ARE-ISSUES).
- **The 24x7 family is deliberately out of scope.** Since #2026-24, on or after
  trade date 2026-05-04, most CDE futures trade 24x7 with weekly Friday,
  quarterly weekend and ad-hoc maintenance windows. The venue default stays the
  23x5 grid that copper, platinum, nano crude oil, natural gas and the
  Mag7 + Crypto equity index futures retain. A 24x7 product family needs its own
  `MarketHoursKey` and its own sourced windows; none is claimed here, and the
  caller must not read the venue default as covering those roots.
- **A golden-fixture consequence, recorded so it is not rediscovered.** The
  2026-08-22 fixture instant in `tests/golden/normal_week_grids.txt` predates the
  knowledge-bound row, so it renders the dated grid without the Pre-Open.

## Module narrative (moved from src/calendar/schedules/futures/us/coinbase_derivatives.rs on 2026-09-12 UTC)

The venue default is CDE's recurring 23x5 futures grid: Sunday through
Friday, 17:00-16:00 CT, with the daily 16:00-17:00 break. The four launch
certifications filed 2021-06-04 state that grid, and every later dated
filing through #2026-24 restates it, so no revision separates launch from
the 2026-09-11 review date. Since #2026-24 (on or after trade date 2026-05-04) most CDE futures
trade 24x7; this grid is the one copper, platinum, nano crude oil, natural
gas and Mag7 + Crypto equity index futures retain. The 24x7 family needs its
own product-family key at the caller.
<https://www.cftc.gov/filings/ptc/ptc060421lmxdcm001.pdf>
<https://www.cftc.gov/filings/orgrules/rules0416261571.pdf>
<https://docs.cdp.coinbase.com/derivatives/introduction/market-hours>

ORDER ENTRY, NOT TRADING. Pre-Open quoting accepts orders for the coming
session and nothing matches until the 17:00 open. The Pre-Open phase is
documented from 2021 without a time, and its 16:50 start is first witnessed
in a 2025 capture of the market-hours page, so no source dates its onset: it
enters only at the knowledge-bound row below, and the dated profiles before
it carry no Pre-Open.

The dated grid from launch: the sourced trading session, no Pre-Open.

FairX, as CDE then traded, opened for trading on Monday 2021-06-28 at 09:00
ET with no Sunday-evening session before it. The operator's homepage banner
names the day and time; its captures from 2021-06-22 fix the year, and the
2021-08-02 capture reports the venue open. The launch-day profile starts
that first session at the launch instant, so its bounds never reach back to
a Sunday 17:00 that did not trade. The Monday-evening session that runs into
the next day is identical in both profiles, so the day-level switch to the
full grid never splits it.
<https://web.archive.org/web/20210622222253/https://www.fairx.com/>
<https://web.archive.org/web/20210802230534/https://www.fairx.com/>

2021-06-28 13:00:00 UTC, 08:00 CDT. An exact instant is required; this
launch is not a venue-local-midnight revision.

Knowledge-bound row, dated at the UTC date of the review that verified the
16:50 Pre-Open (LAW-UTC-DATES). It adds only that queue, makes no onset
claim, never moves forward, and a sourced onset day replaces it. One
consequence is visible in `tests/golden/normal_week_grids.txt`, whose
2026-08-22 fixture instant renders the dated grid without the Pre-Open.

The 2026 Thanksgiving/Christmas session-hours publication is tracked in #388.
Re-checked 2026-11-03 UTC: the operator's trading-resources page listed the
2026-11-26 Thanksgiving, 2026-11-27 day-after and 2026-12-25 Christmas dates
without a linked Market Notice or a stated session instant. The Thanksgiving
half of that gap closed on 2026-11-18 UTC: notice 26-41 (posted 11/17/2026)
issued with its own session grid, and the module ships its rows for trade
dates 2026-11-26 and 2026-11-27. The Christmas 2026 part closed on 2026-12-19
UTC with notices 26-44 and 26-44.1 (2026-12-24 early close 12:00 CT, 2026-12-25
closed, 2026-12-28 audited normal). Notice 26-45 supplies the remaining
New Year schedule for #388, as recorded in the 2027 table above.
