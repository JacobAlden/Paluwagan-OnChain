# Paluwagan On-Chain

A paluwagan (rotating savings circle) run by a Soroban smart contract on Stellar testnet.

## Problem
In a paluwagan, members pay into a shared pot and take turns receiving it. It relies on trusting one person to hold the money and keep track of who has paid.

## Solution
The smart contract holds the pot, records who has paid, and pays each round's pot to the next member in join order.

## Contract functions
| Function | What it does |
|---|---|
| `create` | Sets the organizer, token, amount and number of members |
| `join` | Adds a member |
| `contribute` | Pays the current round |
| `payout` | Sends the pot to this round's member |
| `status` | Shows the current state of the circle |

## Testnet deployment
Demo contract: `CCM6TRYZCG2EHQJEE6JP4NJZBPMKHB5A3XWQU7N5YD3QTKRQ6I5OMEBS`

The project and contract are also registered on Velo.

## Run the demo
1. Build: `stellar contract build`
2. Deploy a fresh contract: `stellar contract deploy --wasm target\wasm32v1-none\release\paluwagan.wasm --source alice --network testnet`
3. Start the page: `cd web`, then `python -m http.server 8000`
4. Open http://localhost:8000, enter the new contract ID and three funded testnet secret keys.
5. Create, join (3 members), contribute (3 members), pay out.

The page is a testnet demo only. Never use real wallet keys or commit any key.

## Next steps
- Wallet signing in the app, including Noir tap-to-contribute
- Late-payment penalties
- Random payout order
- Multiple circles
- Velo fee sponsorship
