import os

from sendy_sdk import SendyClient

with SendyClient(os.environ["SENDY_API_KEY"]) as client:
    wallets = client.wallets()
    print(wallets["allAddresses"])
