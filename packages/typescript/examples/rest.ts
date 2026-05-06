import { SendyClient } from '@mvritz/sendy-sdk';

const client = new SendyClient({
  apiKey: process.env.SENDY_API_KEY ?? '',
});

const wallets = await client.wallets();
console.log(wallets.allAddresses);
