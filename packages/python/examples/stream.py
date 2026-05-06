import os

from sendy_sdk import SendyClient

wallet_address = os.environ["SENDY_WALLET_ADDRESS"]

with SendyClient(os.environ["SENDY_API_KEY"]) as client:
    socket = client.connect_wallet_trade_stream(wallet_address)

    @socket.on("trade", namespace="/sdk/wallet")
    def on_trade(data):
        print("trade", data.get("tokenAddress"), data.get("side"))

    socket.wait()
