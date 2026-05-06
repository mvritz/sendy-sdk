# @mvritz/sendy-sdk

TypeScript SDK for Sendy's documented `/api/v2/sdk/*` API key surface.

```bash
npm install @mvritz/sendy-sdk
```

```ts
import { SendyClient } from '@mvritz/sendy-sdk';

const client = new SendyClient({ apiKey: process.env.SENDY_API_KEY! });
const wallets = await client.wallets();
```

Realtime streams use Socket.IO:

```ts
const socket = client.connectWalletTradeStream('YOUR_WALLET');
socket.on('trade', (trade) => console.log(trade.tokenAddress, trade.side));
```
