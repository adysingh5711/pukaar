#!/usr/bin/env bash
# Send LEZ on the PUBLIC testnet from the Basecamp wallet copy to a public account that has never received anything.
# Such an account is named by its INITIAL KEY (hex, "00" + key commitment), not by its address; the wallet UI has no field for it.
# Usage: PAYER=<your public account id> LEZ_V041=<checkout> I_APPROVE_TESTNET_WRITE=1 scripts/send-testnet.sh <initial-key-hex> <amount-in-lepta>   (1 LEZ = 1000000000 lepta)
# Uses a copy of the Basecamp wallet in DEPLOY_HOME, and asks for the wallet password at the prompt (never stored).
set -euo pipefail
cd "$(dirname "$0")/.."
[ "${I_APPROVE_TESTNET_WRITE:-}" = 1 ] || { echo "set I_APPROVE_TESTNET_WRITE=1: this sends a real testnet transaction" >&2; exit 2; }
[ $# -eq 2 ] || { echo "usage: $0 <initial-key-hex> <amount-in-lepta>" >&2; exit 2; }
KEY=$1; AMOUNT=$2
[[ $KEY =~ ^00[0-9a-f]{64}$ ]] || { echo "the initial key must be 66 hex characters starting with 00" >&2; exit 2; }
[[ $AMOUNT =~ ^[0-9]+$ ]] || { echo "the amount must be a whole number of lepta" >&2; exit 2; }

LEZ_V041=${LEZ_V041:?set LEZ_V041 to your logos-execution-zone v0.4.1 checkout}
DIR=${DEPLOY_HOME:-$HOME/.local/share/pukaar-deploy/wallet}
PAYER=${PAYER:?set PAYER to your public account id (the sender)}
[ -f "$DIR/storage.json" ] || { echo "no wallet copy at $DIR: copy the Basecamp wallet there first" >&2; exit 1; }
export PATH="$LEZ_V041/target/release:$PATH" LEE_WALLET_HOME_DIR="$DIR"
read -rsp "Basecamp wallet password: " LEE_WALLET_PASSWORD; echo; export LEE_WALLET_PASSWORD
w() { scripts/lez-testnet.sh "$@"; }

echo "== payer"; w account get --account-id "Public/$PAYER"
echo "== dry run (nothing is sent). A red 'would revert' line means stop."
w auth-transfer send --dry-run --from "Public/$PAYER" --to-initial-key "$KEY" --amount "$AMOUNT"
read -rp "Send $AMOUNT lepta? Type yes: " ok; [ "$ok" = yes ] || { echo "stopped"; exit 1; }
w auth-transfer send --from "Public/$PAYER" --to-initial-key "$KEY" --amount "$AMOUNT"
