# Proviso contracts

Purchasing and budgeting on Stellar. An approved order reserves a department's budget, the seller is paid only for accepted items, and the rest returns to that budget.

This repository holds the Soroban smart contract, one per organization.

> **Status: scaffold.** Data models, events, errors and test placeholders exist. Every function returns an error, and the constructor fails on purpose, so this version cannot be deployed or hold money.

## How it will work

1. A department has a budget of 1,000 USDC.
2. Someone orders 10 items at 50 USDC each, and two people approve. 500 is reserved.
3. The seller checks that the money is reserved, then delivers.
4. The receiver accepts 8 of 10. The seller is paid 400 at once.
5. The order is closed. 100 returns to the budget, leaving 600 available.

Contracts cannot be upgraded after deployment, silence never triggers a payment, and only hashes of private details go on-chain.

| Repository | Job |
|---|---|
| **Proviso-contracts** (this one) | The rules and the money |
| [Proviso-sdk](https://github.com/Provisopay/Proviso-sdk) | Safe access to the contract |
| [Proviso-api](https://github.com/Provisopay/Proviso-api) | Private details, search and indexing |
| [Proviso-web](https://github.com/Provisopay/Proviso-web) | The app people use |

## Install

Needs [Rust](https://rustup.rs), Python 3 and make. The correct Rust toolchain installs itself from `rust-toolchain.toml`.

```bash
git clone https://github.com/Provisopay/Proviso-contracts.git
cd Proviso-contracts
make setup
```

## Usage

| Command | What it does |
|---|---|
| `make check` | Everything CI runs: format, lint, tests and roadmap |
| `make test` | Tests only |
| `make build` | Builds the WebAssembly. Needs [Stellar CLI](https://developers.stellar.org/docs/tools/cli) 30 or later |

## Tests

`make check` passes today, but most tests are ignored placeholders that name the roadmap task that will fill them. The one real test proves the scaffold cannot be deployed. The 15 purchase scenarios are in [scenarios.json](scenarios/scenarios.json).

## Deployment

Not deployed to any network. Testnet deployment is task C-21, and its address and code hash will be recorded in [deployments/testnet.json](deployments/testnet.json). Mainnet needs an independent audit first.

## Layout

| Path | Contents |
|---|---|
| `contracts/org/src/` | The contract. Changes need maintainer approval |
| `contracts/org/tests/` | Scenario, attack, random and limit tests |
| `scenarios/` | Purchases shared with the SDK's mock |
| `docs/` | Requirements, architecture, flows and decisions for all repositories |

## Environment variables

Copy `.env.example` to `.env`. Never commit `.env`.

| Variable | Purpose |
|---|---|
| `STELLAR_NETWORK` | Network name. Use `testnet` |
| `STELLAR_RPC_URL` | Stellar RPC server |
| `STELLAR_ACCOUNT` | Name of a Stellar CLI identity. Never a secret key |

Nothing reads these yet.

## Contributing

1. Pick an issue labelled [`ready`](https://github.com/Provisopay/Proviso-contracts/issues?q=is%3Aopen+label%3Aready). Nothing blocks those.
2. Wait to be assigned.
3. Read [CONTRIBUTING.md](CONTRIBUTING.md) and [the limits](docs/Constraints.md) first.

Please follow the [Code of Conduct](CODE_OF_CONDUCT.md). Report security problems [privately](SECURITY.md).

## Read next

- [Requirements](docs/PRD.md) and [architecture](docs/ARCHITECTURE.md)
- [Data flows](docs/FLOW.md) and [decisions](docs/Decision.md)
- [Roadmap](ROADMAP.md): all remaining work
- [AGENTS.md](AGENTS.md): rules for coding agents

## License

Apache-2.0 has been chosen ([D-025](docs/Decision.md)), but the `LICENSE` file is not added yet. Until it is, all rights are reserved and outside contributions cannot be merged.
