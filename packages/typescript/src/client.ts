import { io, type Socket } from 'socket.io-client';
import { SendyAPIError } from './errors.js';
import {
  DEFAULT_SENDY_API_V2_URL,
  DEFAULT_SENDY_WS_ORIGIN,
  DEFAULT_SOCKET_IO_PATH,
  type JsonValue,
  type SendyClientOptions,
  type WalletActivityRequest,
  type WalletBalanceHistoryRequest,
  type WalletMintTradesRequest,
  type WalletPositionsRequest,
  type WalletTokenPnlRequest,
  type WalletsResponse,
  type WalletTradeEvent,
  type WalletTradeStreamOptions,
  type WalletTradeStreamReady,
} from './types.js';

type ServerToClientEvents = {
  ready: (payload: WalletTradeStreamReady) => void;
  trade: (payload: WalletTradeEvent) => void;
  error: (payload: { error?: string; [key: string]: unknown }) => void;
};

type ClientToServerEvents = Record<string, never>;

export type WalletTradeSocket = Socket<ServerToClientEvents, ClientToServerEvents>;

export class SendyClient {
  private readonly apiKey: string;
  private readonly baseUrl: string;
  private readonly wsOrigin: string;
  private readonly socketIoPath: string;
  private readonly fetchFn: typeof fetch;

  constructor(options: SendyClientOptions) {
    const apiKey = options.apiKey.trim();
    if (!apiKey) {
      throw new Error('SendyClient requires a non-empty apiKey.');
    }

    this.apiKey = apiKey;
    this.baseUrl = stripTrailingSlash(options.baseUrl ?? DEFAULT_SENDY_API_V2_URL);
    this.wsOrigin = stripTrailingSlash(options.wsOrigin ?? DEFAULT_SENDY_WS_ORIGIN);
    this.socketIoPath = normalizeSocketIoPath(options.socketIoPath ?? DEFAULT_SOCKET_IO_PATH);
    this.fetchFn = options.fetch ?? globalThis.fetch;

    if (typeof this.fetchFn !== 'function') {
      throw new Error('SendyClient requires fetch. Use Node 18+ or pass a fetch implementation.');
    }
  }

  wallets(): Promise<WalletsResponse> {
    return this.request<WalletsResponse>('GET', '/sdk/wallets');
  }

  walletBalanceHistory(input: WalletBalanceHistoryRequest): Promise<JsonValue> {
    return this.request('POST', '/sdk/wallet/balance-history', input);
  }

  walletPositions(input: WalletPositionsRequest): Promise<JsonValue> {
    return this.request('POST', '/sdk/wallet/positions', input);
  }

  walletTokenPnl(input: WalletTokenPnlRequest): Promise<JsonValue> {
    return this.request('POST', '/sdk/wallet/token-pnl', input);
  }

  walletActivity(input: WalletActivityRequest): Promise<JsonValue> {
    return this.request('POST', '/sdk/wallet/activity', input);
  }

  walletMintTrades(input: WalletMintTradesRequest): Promise<JsonValue> {
    return this.request('POST', '/sdk/wallet/mint-trades', input);
  }

  connectWalletTradeStream(walletAddress: string, options: WalletTradeStreamOptions = {}): WalletTradeSocket {
    return this.connectWalletStream(walletAddress, options.tokenMint);
  }

  connectWalletTradesForToken(walletAddress: string, tokenMint: string): WalletTradeSocket {
    return this.connectWalletStream(walletAddress, tokenMint);
  }

  private connectWalletStream(walletAddress: string, tokenMint?: string): WalletTradeSocket {
    const auth: Record<string, string> = {
      apiKey: this.apiKey,
      walletAddress,
    };
    if (tokenMint) {
      auth.tokenMint = tokenMint;
    }

    return io(`${this.wsOrigin}/sdk/wallet`, {
      path: this.socketIoPath,
      transports: ['websocket'],
      auth,
    });
  }

  private async request<T = JsonValue>(method: 'GET' | 'POST', path: string, body?: unknown): Promise<T> {
    const headers: Record<string, string> = {
      'X-API-Key': this.apiKey,
    };
    const init: RequestInit = {
      method,
      headers,
    };

    if (body !== undefined) {
      headers['Content-Type'] = 'application/json';
      init.body = JSON.stringify(body);
    }

    const response = await this.fetchFn(`${this.baseUrl}${path}`, init);
    const payload = await readPayload(response);

    if (!response.ok) {
      const code = extractErrorCode(payload);
      const message = code ? `Sendy API error ${response.status}: ${code}` : `Sendy API error ${response.status}`;
      throw new SendyAPIError(message, {
        status: response.status,
        code,
        response: payload,
      });
    }

    return payload as T;
  }
}

async function readPayload(response: Response): Promise<JsonValue | string | null> {
  const text = await response.text();
  if (!text) {
    return null;
  }

  const contentType = response.headers.get('content-type') ?? '';
  if (contentType.includes('application/json')) {
    return JSON.parse(text) as JsonValue;
  }

  try {
    return JSON.parse(text) as JsonValue;
  } catch {
    return text;
  }
}

function extractErrorCode(payload: JsonValue | string | null): string | undefined {
  if (payload && typeof payload === 'object' && !Array.isArray(payload)) {
    const maybeError = payload.error;
    if (typeof maybeError === 'string') {
      return maybeError;
    }
  }
  return undefined;
}

function stripTrailingSlash(value: string): string {
  return value.replace(/\/+$/, '');
}

function normalizeSocketIoPath(value: string): string {
  return value.startsWith('/') ? value : `/${value}`;
}
