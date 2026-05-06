from __future__ import annotations

from typing import Any, Dict, Literal, Optional

import httpx
import socketio

DEFAULT_SENDY_API_V2_URL = "https://api.sendy.lol/api/v2"
DEFAULT_SENDY_WS_ORIGIN = "https://api.sendy.lol"
DEFAULT_SOCKET_IO_PATH = "socket.io"

Timeframe = Literal["day", "week", "month", "year"]
JsonDict = Dict[str, Any]


class SendyAPIError(Exception):
    """Raised when Sendy returns a non-2xx API response."""

    def __init__(self, status_code: int, payload: Any):
        self.status_code = status_code
        self.payload = payload
        self.code = payload.get("error") if isinstance(payload, dict) else None
        detail = f": {self.code}" if self.code else ""
        super().__init__(f"Sendy API error {status_code}{detail}")


class SendyClient:
    """Synchronous Sendy SDK client."""

    def __init__(
        self,
        api_key: str,
        *,
        base_url: str = DEFAULT_SENDY_API_V2_URL,
        ws_origin: str = DEFAULT_SENDY_WS_ORIGIN,
        socketio_path: str = DEFAULT_SOCKET_IO_PATH,
        timeout: float = 30.0,
        client: Optional[httpx.Client] = None,
    ) -> None:
        api_key = api_key.strip()
        if not api_key:
            raise ValueError("SendyClient requires a non-empty api_key.")

        self.api_key = api_key
        self.base_url = base_url.rstrip("/")
        self.ws_origin = ws_origin.rstrip("/")
        self.socketio_path = socketio_path.lstrip("/")
        self._owns_client = client is None
        self._client = client or httpx.Client(timeout=timeout)

    def __enter__(self) -> "SendyClient":
        return self

    def __exit__(self, *_exc: object) -> None:
        self.close()

    def close(self) -> None:
        if self._owns_client:
            self._client.close()

    def wallets(self) -> JsonDict:
        return self._request("GET", "/sdk/wallets")

    def wallet_balance_history(self, wallet_address: str, *, timeframe: Timeframe) -> Any:
        return self._request(
            "POST",
            "/sdk/wallet/balance-history",
            {"walletAddress": wallet_address, "timeframe": timeframe},
        )

    def wallet_positions(self, wallet_address: str) -> Any:
        return self._request("POST", "/sdk/wallet/positions", {"walletAddress": wallet_address})

    def wallet_token_pnl(self, wallet_address: str, *, mint: Optional[str] = None) -> Any:
        body: JsonDict = {"walletAddress": wallet_address}
        if mint is not None:
            body["mint"] = mint
        return self._request("POST", "/sdk/wallet/token-pnl", body)

    def wallet_activity(self, wallet_address: str, *, limit: Optional[int] = None) -> Any:
        body: JsonDict = {"walletAddress": wallet_address}
        if limit is not None:
            body["limit"] = limit
        return self._request("POST", "/sdk/wallet/activity", body)

    def wallet_mint_trades(self, wallet_address: str, *, address: str) -> Any:
        return self._request(
            "POST",
            "/sdk/wallet/mint-trades",
            {"walletAddress": wallet_address, "address": address},
        )

    def connect_wallet_trade_stream(self, wallet_address: str) -> socketio.Client:
        return self._connect_wallet_stream(wallet_address)

    def connect_wallet_trades_for_token(self, wallet_address: str, token_mint: str) -> socketio.Client:
        return self._connect_wallet_stream(wallet_address, token_mint=token_mint)

    def _connect_wallet_stream(
        self,
        wallet_address: str,
        *,
        token_mint: Optional[str] = None,
    ) -> socketio.Client:
        sio = socketio.Client()
        auth: JsonDict = {"apiKey": self.api_key, "walletAddress": wallet_address}
        if token_mint:
            auth["tokenMint"] = token_mint

        sio.connect(
            self.ws_origin,
            namespaces=["/sdk/wallet"],
            transports=["websocket"],
            socketio_path=self.socketio_path,
            auth=auth,
        )
        return sio

    def _request(self, method: str, path: str, body: Optional[JsonDict] = None) -> Any:
        response = self._client.request(
            method,
            f"{self.base_url}{path}",
            headers=self._headers,
            json=body,
        )
        return _decode_response(response)

    @property
    def _headers(self) -> Dict[str, str]:
        return {"X-API-Key": self.api_key}


class AsyncSendyClient:
    """Asynchronous Sendy SDK client."""

    def __init__(
        self,
        api_key: str,
        *,
        base_url: str = DEFAULT_SENDY_API_V2_URL,
        ws_origin: str = DEFAULT_SENDY_WS_ORIGIN,
        socketio_path: str = DEFAULT_SOCKET_IO_PATH,
        timeout: float = 30.0,
        client: Optional[httpx.AsyncClient] = None,
    ) -> None:
        api_key = api_key.strip()
        if not api_key:
            raise ValueError("AsyncSendyClient requires a non-empty api_key.")

        self.api_key = api_key
        self.base_url = base_url.rstrip("/")
        self.ws_origin = ws_origin.rstrip("/")
        self.socketio_path = socketio_path.lstrip("/")
        self._owns_client = client is None
        self._client = client or httpx.AsyncClient(timeout=timeout)

    async def __aenter__(self) -> "AsyncSendyClient":
        return self

    async def __aexit__(self, *_exc: object) -> None:
        await self.aclose()

    async def aclose(self) -> None:
        if self._owns_client:
            await self._client.aclose()

    async def wallets(self) -> JsonDict:
        return await self._request("GET", "/sdk/wallets")

    async def wallet_balance_history(self, wallet_address: str, *, timeframe: Timeframe) -> Any:
        return await self._request(
            "POST",
            "/sdk/wallet/balance-history",
            {"walletAddress": wallet_address, "timeframe": timeframe},
        )

    async def wallet_positions(self, wallet_address: str) -> Any:
        return await self._request("POST", "/sdk/wallet/positions", {"walletAddress": wallet_address})

    async def wallet_token_pnl(self, wallet_address: str, *, mint: Optional[str] = None) -> Any:
        body: JsonDict = {"walletAddress": wallet_address}
        if mint is not None:
            body["mint"] = mint
        return await self._request("POST", "/sdk/wallet/token-pnl", body)

    async def wallet_activity(self, wallet_address: str, *, limit: Optional[int] = None) -> Any:
        body: JsonDict = {"walletAddress": wallet_address}
        if limit is not None:
            body["limit"] = limit
        return await self._request("POST", "/sdk/wallet/activity", body)

    async def wallet_mint_trades(self, wallet_address: str, *, address: str) -> Any:
        return await self._request(
            "POST",
            "/sdk/wallet/mint-trades",
            {"walletAddress": wallet_address, "address": address},
        )

    async def connect_wallet_trade_stream(self, wallet_address: str) -> socketio.AsyncClient:
        return await self._connect_wallet_stream(wallet_address)

    async def connect_wallet_trades_for_token(
        self,
        wallet_address: str,
        token_mint: str,
    ) -> socketio.AsyncClient:
        return await self._connect_wallet_stream(wallet_address, token_mint=token_mint)

    async def _connect_wallet_stream(
        self,
        wallet_address: str,
        *,
        token_mint: Optional[str] = None,
    ) -> socketio.AsyncClient:
        sio = socketio.AsyncClient()
        auth: JsonDict = {"apiKey": self.api_key, "walletAddress": wallet_address}
        if token_mint:
            auth["tokenMint"] = token_mint

        await sio.connect(
            self.ws_origin,
            namespaces=["/sdk/wallet"],
            transports=["websocket"],
            socketio_path=self.socketio_path,
            auth=auth,
        )
        return sio

    async def _request(self, method: str, path: str, body: Optional[JsonDict] = None) -> Any:
        response = await self._client.request(
            method,
            f"{self.base_url}{path}",
            headers=self._headers,
            json=body,
        )
        return _decode_response(response)

    @property
    def _headers(self) -> Dict[str, str]:
        return {"X-API-Key": self.api_key}


def _decode_response(response: httpx.Response) -> Any:
    try:
        payload = response.json()
    except ValueError:
        payload = response.text

    if response.is_error:
        raise SendyAPIError(response.status_code, payload)

    return payload
