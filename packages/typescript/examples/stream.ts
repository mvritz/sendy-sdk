import { SendyClient } from '@mvritz/sendy-sdk';

const walletAddress = process.env.SENDY_WALLET_ADDRESS ?? '';
const client = new SendyClient({
  apiKey: process.env.SENDY_API_KEY ?? '',
});

const socket = client.connectWalletTradeStream(walletAddress);
socket.on('ready', (payload) => console.log('ready', payload));
socket.on('trade', (trade) => console.log('trade', trade.tokenAddress, trade.side));
socket.on('error', (error) => console.error('stream error', error));
