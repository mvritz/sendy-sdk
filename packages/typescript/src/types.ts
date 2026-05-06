export const DEFAULT_SENDY_API_V2_URL = 'https://api.sendy.lol/api/v2';
export const DEFAULT_SENDY_WS_ORIGIN = 'https://api.sendy.lol';
export const DEFAULT_SOCKET_IO_PATH = '/socket.io';

export type JsonPrimitive = string | number | boolean | null;
export type JsonValue = JsonPrimitive | JsonValue[] | { [key: string]: JsonValue };
export type JsonObject = { [key: string]: JsonValue };

export type Timeframe = 'day' | 'week' | 'month' | 'year';

export type SendyClientOptions = {
  apiKey: string;
  baseUrl?: string;
  wsOrigin?: string;
  socketIoPath?: string;
  fetch?: typeof fetch;
};

export type WalletsResponse = {
  associatedWallets: string[];
  trackedWallets: Array<{
    id: string | number;
    walletAddress: string;
    displayName: string | null;
  }>;
  allAddresses: string[];
};

export type WalletBalanceHistoryRequest = {
  walletAddress: string;
  timeframe: Timeframe;
};

export type WalletPositionsRequest = {
  walletAddress: string;
};

export type WalletTokenPnlRequest = {
  walletAddress: string;
  mint?: string | null;
};

export type WalletActivityRequest = {
  walletAddress: string;
  limit?: number;
};

export type WalletMintTradesRequest = {
  walletAddress: string;
  address: string;
};

export type WalletTradeStreamReady = {
  walletAddress: string;
  filter: 'all' | 'token';
  tokenMint: string | null;
};

export type WalletTradeEvent = {
  wallet: string;
  ticker?: string;
  time?: number | string;
  tokenAddress: string;
  side?: string;
  marketCap?: number;
  atMarketCap?: number;
  price?: number;
  solAmount?: number;
  pnlSol?: number;
  pnlUsd?: number;
  txHash?: string;
  txSubType?: string;
  [key: string]: unknown;
};

export type WalletTradeStreamOptions = {
  tokenMint?: string;
};
