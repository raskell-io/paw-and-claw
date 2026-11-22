# Skirmish review — 2026-11-22

The four requested priorities were phone usability, battle drama, match flow and faction
balance. This pass corrects observable problems while retaining the Advance Wars combat
tables, commander powers and luck rules. Campaign expansion remains deferred.

## Changes

- Phone menus reserve room for footers and notices. Short setup screens use more of their
  height for the active tab. Results keep rematch/title actions visible. Safari's canvas
  reserves the Home indicator inset as well as the notch and tracks dynamic viewport height.
- Counterattacks and first strikes receive a windup cue. Ranged arrival and impact sound
  coincide with damage. A defeated fighter retreats and fades after its HP reaches zero.
  The existing transparent duel over the dimmed board and terrain ground patches remain.
- AI uses its own fog, commander bonuses, secondary weapons and legal movement budget.
  Stale actions replan; hidden blockers stop movement without overlap or free travel.
  Threats count each enemy once per tile. Corrected property scoring and scouting priorities
  prevent armies from camping when opponents are unseen.
- Recruitment considers specialist counters and commander city production. Fresh setup
  starts on Twin Bases; maps disclose uneven opening resources and two-army games offer
  side swapping. Exact day-limit ties are draws, including a usable result screen.

## Verification

- `cargo test --offline -q`: 118 passed, one catalog sweep intentionally ignored.
- `cargo test --offline skirmish_catalog_audit -- --ignored --nocapture`: all 24 built-in
  layouts, each with fog on and off, using all 28 commanders across 48 complete matches.
  Every match included combat. Outcomes: 38 day limits, nine eliminations, one HQ capture.
  Each tick checks positive bounded HP and no overlapping units. These matches use actual
  AI, production, captures, commander powers, upkeep, combat and victory systems; only
  visual travel is completed instantly and battle presentation is off.
- Native screenshot checks: 667×240 and 750×320 phone viewports, plus 1280×720 desktop;
  main-menu scrolling, setup tabs, recruitment with insufficient funds, victory/draw actions,
  counterattack, ranged and defeat scenes. Real touch messages open and dismiss the turn drawer.
- Native input-driven flow: recruit a unit and verify its cost/exhaustion; manual save matches
  autosave. Capture an HQ halfway, save, reload, finish the next turn's capture, reach an HQ
  victory, and choose Play again to return to setup. Verified saved capture progress and logs.
- Local scripts, logs and screenshots: `.sprite-work/skirmish-polish-20261122/` (ignored).

## Limits and next playtest

Physical iPhone Safari and home-screen mode still need device testing. Native phone-size
checks do not prove browser touch behavior. Check scrolling with browser bars visible,
recruitment, battle timing, save/resume and rematch on the deployed version.

The catalog sweep is a flow and legality check, not a controlled win-rate tournament:
commander pairs differ between runs. Equal opening resources do not prove terrain balance.
Most games reached the 30-day cap; longer games, naval routes and human commander matchups
remain the next balance review. No arbitrary unit or commander stat changes were made.
