#!/usr/bin/env bash
# Guarded wallet (LEZ v0.4.1) for the PUBLIC LEZ testnet. Allowlist: anything not listed needs I_APPROVE_TESTNET_WRITE=1,
# and even then it runs only if the sequencer's `getZoneId` is the pinned testnet zone (PUKAAR_ZONE_ID).
# The wallet storage is encrypted: export LEE_WALLET_PASSWORD (the password is never stored here), or the wallet prompts on the TTY.
# Use a wallet home created by the v0.4.1 wallet; the zone of the v0.3.1 testnet was another one.
export LEE_WALLET_HOME_DIR=${LEE_WALLET_HOME_DIR:-/Users/aditya.s/Dev/Hackathons/logos-works/wallet-homes/testnet}
ZONE=${PUKAAR_ZONE_ID:-52a0e23142834d7fd34215a14622015982d3c0b2e5c0252a74addf9bb6671bcb}
ok=0
# help/version only as the first argument or the sole argument after a subcommand (`wallet account --help`)
case "${1:-}${2:+ }${2:-}" in
  "-h"|"--help"|"-V"|"--version") ok=1;;
  *) [ "$#" -le 2 ] && case "${2:-}" in -h|--help) ok=1;; esac;;
esac
case "${1:-}" in
  ""|help|check-health|chain-info) ok=1;;
  account) case "${2:-}" in get|id|list|ls) ok=1;; esac;;
  config) case "${2:-}" in get|description) ok=1;; esac;;
  group) case "${2:-}" in list|ls) ok=1;; esac;;
  keycard) case "${2:-}" in available) ok=1;; esac;;
esac
# ponytail: allowlist, so new/unknown subcommands (writes, signing, bridge, loader, change-network) are refused by default.
if [ "$ok" != 1 ]; then
  [ "${I_APPROVE_TESTNET_WRITE:-}" = 1 ] || { echo "lez-testnet.sh: refused '$*' (may write or send). Set I_APPROVE_TESTNET_WRITE=1 to allow." >&2; exit 2; }
  # A read-only JSON-RPC call to the wallet's own sequencer, before any signature leaves this machine.
  seq=$(jq -r .sequencer.sequencer_addr "$LEE_WALLET_HOME_DIR/wallet_config.json")
  got=$(curl -fsS -m 20 -X POST "$seq" -H 'content-type: application/json' -d '{"jsonrpc":"2.0","id":1,"method":"getZoneId","params":[]}' | jq -r .result)
  [ "$got" = "$ZONE" ] || { echo "lez-testnet.sh: refused: $seq reports zone '$got', not the pinned $ZONE" >&2; exit 2; }
fi
exec wallet "$@"
