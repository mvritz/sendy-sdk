<p align="center">
  <img src="./assets/sendy-splash.png" alt="Sendy app splash screen" width="180" />
</p>

<h1 align="center">Sendy SDK</h1>

<p align="center">
  Production-ready SDKs for the Sendy API, published for TypeScript, Python, and Rust from a single monorepo.
</p>

<p align="center">
  <a href="https://www.npmjs.com/package/@mvritz/sendy-sdk">
    <img alt="npm version" src="https://img.shields.io/npm/v/%40mvritz%2Fsendy-sdk?style=for-the-badge&amp;logo=npm&amp;color=CB3837" />
  </a>
  <a href="https://pypi.org/project/sendy-sdk/">
    <img alt="PyPI version" src="https://img.shields.io/pypi/v/sendy-sdk?style=for-the-badge&amp;logo=pypi&amp;color=3775A9" />
  </a>
  <a href="https://crates.io/crates/sendy-sdk">
    <img alt="crates.io version" src="https://img.shields.io/crates/v/sendy-sdk?style=for-the-badge&amp;logo=rust&amp;color=DEA584" />
  </a>
  <a href="./LICENSE">
    <img alt="license" src="https://img.shields.io/badge/license-MIT-111827?style=for-the-badge" />
  </a>
</p>

<p align="center">
  <a href="https://sendy.lol/docs">Documentation</a>
  |
  <a href="https://sendy.lol/docs/authentication">Authentication</a>
  |
  <a href="https://sendy.lol/dashboard/developer/api-keys">API Keys</a>
  |
  <a href="https://github.com/mvritz/sendy-sdk">GitHub</a>
</p>

---

## Overview

Sendy is a Solana memecoin portfolio and trading product. This repository contains the official SDK layer for developers who want to query their own Sendy wallet data from backend services, scripts, bots, dashboards, and internal tooling.

The SDKs are intentionally thin and transparent:

- Every REST request targets `https://api.sendy.lol/api/v2/sdk/*`.
- Authentication uses the `X-API-Key` header.
- Responses are decoded as JSON and preserve the public Sendy API shape.
- Wallet-scoped routes only work for wallets associated with your Sendy account or wallets already tracked in Sendy.
- Realtime wallet trades stream through the Socket.IO namespace `/sdk/wallet`.

## Packages

| Language | Registry | Install | Package |
| --- | --- | --- | --- |
| TypeScript | [npm](https://www.npmjs.com/package/@mvritz/sendy-sdk) | `npm install @mvritz/sendy-sdk` | `@mvritz/sendy-sdk` |
| Python | [PyPI](https://pypi.org/project/sendy-sdk/) | `pip install sendy-sdk` | `sendy-sdk` |
| Rust | [crates.io](https://crates.io/crates/sendy-sdk) | `sendy-sdk = "0.1"` | `sendy-sdk` |

## API Surface

| Capability | Route | SDK helper |
| --- | --- | --- |
| Eligible wallets | `GET /sdk/wallets` | `wallets` |
| Balance history | `POST /sdk/wallet/balance-history` | `walletBalanceHistory` / `wallet_balance_history` |
| Positions | `POST /sdk/wallet/positions` | `walletPositions` / `wallet_positions` |
| Token PnL | `POST /sdk/wallet/token-pnl` | `walletTokenPnl` / `wallet_token_pnl` |
| Activity snapshot | `POST /sdk/wallet/activity` | `walletActivity` / `wallet_activity` |
| Mint trades | `POST /sdk/wallet/mint-trades` | `walletMintTrades` / `wallet_mint_trades` |
| Wallet trade stream | Socket.IO `/sdk/wallet` | `connectWalletTradeStream` / `connect_wallet_trade_stream` |

## Getting an API Key

Sendy API keys are created from the web dashboard. The dashboard login is QR-based so your mobile wallet session stays the source of truth.

1. Open [sendy.lol/dashboard/login](https://sendy.lol/dashboard/login) on desktop.
2. Open the Sendy app on your phone.
3. In the app, open the wallet menu.
4. Select **Web Login**.
5. Scan the QR code shown on the dashboard login page.
6. Approve the login on your phone.
7. In the dashboard, open **Developer -> API keys**.
8. Click **Create key**.
9. Copy the key immediately. Sendy only shows the full secret when it is created.
10. Store it in an environment variable such as `SENDY_API_KEY`.

```bash
export SENDY_API_KEY="sendy_..."
```

Keys can be revoked from the same dashboard page. Successful SDK calls count toward the account quota shown in the dashboard.

## Quick Start

### TypeScript

```ts
import { SendyClient } from '@mvritz/sendy-sdk';

const client = new SendyClient({
  apiKey: process.env.SENDY_API_KEY!,
});

const positions = await client.walletPositions({
  walletAddress: 'YOUR_WALLET',
});

console.log(positions);
```

Realtime trade stream:

```ts
import { SendyClient } from '@mvritz/sendy-sdk';

const client = new SendyClient({
  apiKey: process.env.SENDY_API_KEY!,
});

const socket = client.connectWalletTradeStream('YOUR_WALLET');

socket.on('ready', (payload) => {
  console.log('stream ready', payload);
});

socket.on('trade', (trade) => {
  console.log(trade.tokenAddress, trade.side);
});
```

### Python

```py
import os
from sendy_sdk import SendyClient

with SendyClient(os.environ["SENDY_API_KEY"]) as client:
    positions = client.wallet_positions("YOUR_WALLET")
    print(positions)
```

Async client:

```py
import asyncio
import os
from sendy_sdk import AsyncSendyClient

async def main():
    async with AsyncSendyClient(os.environ["SENDY_API_KEY"]) as client:
        wallets = await client.wallets()
        print(wallets["allAddresses"])

asyncio.run(main())
```

### Rust

```rs
use sendy_sdk::SendyClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = SendyClient::new(std::env::var("SENDY_API_KEY")?)?;
    let positions = client.wallet_positions("YOUR_WALLET").await?;
    println!("{positions}");
    Ok(())
}
```

Enable streaming support with the optional feature:

```toml
sendy-sdk = { version = "0.1", features = ["streaming"] }
```

## Authentication and Security

Send the key only from trusted environments such as servers, local scripts, or private automation. Do not embed API keys in public websites, browser bundles, or mobile binaries.

REST requests include:

```http
X-API-Key: sendy_...
Content-Type: application/json
```

Common API errors:

| Status | Code | Meaning |
| --- | --- | --- |
| `401` | `missing_api_key` | No key was provided. |
| `401` | `invalid_api_key` | The key does not resolve to a Sendy account. |
| `403` | `quota_exceeded` | The account quota has been exhausted. |
| `400` | `invalid_wallet` | The wallet is not associated or tracked in Sendy. |
| `400` | `invalid_timeframe` | The timeframe is not `day`, `week`, `month`, or `year`. |
| `400` | `invalid_address` | A mint or address parameter is malformed. |

## Monorepo Layout

```text
.
|-- assets/
|   `-- sendy-splash.png
|-- packages/
|   |-- typescript/   # npm package: @mvritz/sendy-sdk
|   |-- python/       # PyPI package: sendy-sdk
|   `-- rust/         # crates.io crate: sendy-sdk
|-- package.json      # npm workspace for the TypeScript package
`-- README.md
```

## Local Development

Install and validate the TypeScript package:

```bash
npm install
npm run build -w @mvritz/sendy-sdk
npm run typecheck -w @mvritz/sendy-sdk
```

Validate the Python package:

```bash
cd packages/python
python -m venv .venv
source .venv/bin/activate
python -m pip install --upgrade pip build twine
python -m build
python -m twine check dist/*
```

Validate the Rust crate:

```bash
cd packages/rust
cargo check
cargo check --features streaming
cargo package --allow-dirty
```

## Release Checklist

1. Update versions in:
   - `packages/typescript/package.json`
   - `packages/python/pyproject.toml`
   - `packages/rust/Cargo.toml`
2. Run the validation commands above.
3. Publish TypeScript:

```bash
cd packages/typescript
npm publish --access public
```

4. Publish Python:

```bash
cd packages/python
python -m build
python -m twine upload dist/*
```

5. Publish Rust:

```bash
cd packages/rust
cargo publish --dry-run
cargo publish
```

6. Tag the release:

```bash
git tag sdk-v0.1.0
git push origin sdk-v0.1.0
```

## Project Notes

This project demonstrates:

- Multi-language SDK design from one API contract.
- TypeScript package publishing with ESM and declaration output.
- Python packaging with typed modules, sync and async clients, and PyPI distribution.
- Rust API bindings with `reqwest`, optional Socket.IO streaming, and crates.io packaging.
- Developer onboarding through product documentation, dashboard authentication, API-key lifecycle, and usage examples.

## License

MIT. See [LICENSE](./LICENSE).
