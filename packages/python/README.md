# sendy-sdk

Python SDK for Sendy's documented `/api/v2/sdk/*` API key surface.

```bash
pip install sendy-sdk
```

```py
import os
from sendy_sdk import SendyClient

with SendyClient(os.environ["SENDY_API_KEY"]) as client:
    wallets = client.wallets()
```

Async REST and Socket.IO streaming are also available:

```py
import asyncio
import os
from sendy_sdk import AsyncSendyClient

async def main():
    async with AsyncSendyClient(os.environ["SENDY_API_KEY"]) as client:
        socket = await client.connect_wallet_trade_stream("YOUR_WALLET")
        await socket.wait()

asyncio.run(main())
```
