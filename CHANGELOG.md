# Changelog

Notable changes to this repository. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Project scaffold: folders, data models, placeholders and CI checks. No feature works yet
- Code of conduct, security policy and this changelog
- `acceptance_raised` event, the delivery number on `payment_made`, and resulting budget balances on `po_reserved`, `po_cancelled` and `po_closed`
- Plans for the event and data gaps, and for splitting work into issues
- The organization contract: treasury, budgets, members, orders, deliveries, disputes, refunds and freeze, with one `pay_accepted()` for every item payment
- The frozen interface `spec/org.v1.json`, `make wasm`, `make generate` and `make limits`
- Tests: every function group, the 15 scenarios replayed from `scenarios.json`, random sequences against the reference model, liveness, attacks, archived entries and network limits
