#!/usr/bin/env bash
# Local LEZ v0.4.1 sequencer (standalone: mocked Bedrock, dev proofs) and a fresh local wallet.
#   lez-local.sh start     fresh chain and fresh wallet each run (the old ones are deleted), block time LEZ_BLOCK_TIMEOUT (default 2s)
#   lez-local.sh stop | status
# Needs r0vm 3.1.x (LEZ v0.4.1's risc0): `rzup install r0vm 3.1.0`, and R0VM_DIR=<dir of that r0vm> if the r0vm on PATH is older.
# Needs a LEZ v0.4.1 checkout in $LEZ (git tag v0.4.1). The sequencer and the wallet are built from it with
#   cargo build --release --features standalone -p sequencer_service -p wallet        (set LEZ_BIN to use other binaries)
# The chain funds the test payer PAYER_T (default t9: Pukaar test member 9, the runner derives its key) with 10^13 lepta at genesis.
# Local wallet:   LEE_WALLET_HOME_DIR=$LEZ_HOMES/local-v0.4, password LEE_WALLET_PASSWORD (default local-dev), sequencer http://127.0.0.1:3040
# Testnet wallet: scripts/lez-testnet.sh (never mix the two)
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LEZ=${LEZ:-/Users/aditya.s/Dev/Hackathons/logos-works/logos-execution-zone-v0.4}
export LEZ_HOMES=${LEZ_HOMES:-/Users/aditya.s/Dev/Hackathons/logos-works/wallet-homes}
LOG=${LEZ_LOG:-/tmp/lez-sequencer.log}
BIN=${LEZ_BIN:-$LEZ/target/release}
SEQ_HOME=$LEZ_HOMES/sequencer-local
PID=$LEZ_HOMES/sequencer.pid
# The key of the Bedrock node's funded wallet (LEZ Justfile BEDROCK_FUNDING_PUBLIC_KEY). The mocked Bedrock ignores it.
FUNDING_KEY=2e03b2eff5a45478e7e79668d2a146cf2c5c7925bce927f2b1c67f2ab4fc0d26
export LEE_WALLET_HOME_DIR=$LEZ_HOMES/local-v0.4   # not the v0.3.1 home: that one is kept
export LEE_WALLET_PASSWORD=${LEE_WALLET_PASSWORD:-local-dev}
export PATH=${R0VM_DIR:+$R0VM_DIR:}$BIN:$PATH   # R0VM_DIR: the dir of an r0vm 3.1 when the default r0vm on PATH is older

start() {
  [ "$(git -C "$LEZ" describe --tags --exact-match 2>/dev/null)" = v0.4.1 ] || { echo "$LEZ is not a LEZ v0.4.1 checkout" >&2; exit 1; }
  [ -x "$BIN/sequencer_service" ] && [ -x "$BIN/wallet" ] ||
    (cd "$LEZ" && cargo build --release --features standalone -p sequencer_service -p wallet)
  r0vm --version | grep -q ' 3\.1\.' || { echo "needs r0vm 3.1 (rzup install r0vm 3.1.0, then R0VM_DIR=<its dir>): $(r0vm --version)" >&2; exit 1; }
  [ ! -f "$PID" ] || stop
  local runner="$HERE/../programs/pukaar_communities/runner/target/debug/runner"
  (cd "$HERE/../programs/pukaar_communities/runner" && cargo build -q)   # from its own dir: the pinned toolchain
  # The network config with the test payer as the only public genesis account, a faster block time, and no gossip (one node;
  # gossip also parses the DNS config, which fails on some hosts).
  rm -rf "$SEQ_HOME" "$LEE_WALLET_HOME_DIR"; mkdir -p "$SEQ_HOME" "$LEE_WALLET_HOME_DIR"
  jq --arg k "$("$runner" genesis-key "${PAYER_T:-t9}")" --arg t "${LEZ_BLOCK_TIMEOUT:-2s}" \
    '.block_create_timeout = $t | del(.gossip)
     | .genesis.actions |= map(select(has("supply_account") | not))
     | .genesis.actions += [{supply_account: {recipient: {identified: {key: $k}}, balance: 10000000000000}}]' \
    "$LEZ/lez/sequencer/service/networks/local.json" >"$LEZ_HOMES/local-network.json"
  sequencer_service setup "$SEQ_HOME" --config "$LEZ_HOMES/local-network.json" --funding-public-key "$FUNDING_KEY" --create-channel
  RISC0_DEV_MODE=1 RUST_LOG="info,risc0_zkvm=warn,kameo=warn" nohup sequencer_service start "$SEQ_HOME" >"$LOG" 2>&1 &
  echo $! >"$PID"
  echo "started pid $(cat "$PID"), block time ${LEZ_BLOCK_TIMEOUT:-2s}, log $LOG"
  # A wallet config for the local sequencer, then the first command creates the encrypted storage.
  cat >"$LEE_WALLET_HOME_DIR/wallet_config.json" <<'EOF'
{ "sequencer": { "sequencer_addr": "http://127.0.0.1:3040" }, "seq_poll_timeout": "3s", "seq_tx_poll_max_blocks": 15, "seq_poll_max_retries": 10, "seq_block_poll_max_amount": 100 }
EOF
  for _ in $(seq 60); do wallet check-health >/dev/null 2>&1 && break; sleep 1; done
  wallet check-health
  wallet account import public --secret "$("$runner" member-key "${PAYER_T:-t9}" | cut -d' ' -f1)"
}

stop() {
  [ -f "$PID" ] && kill "$(cat "$PID")" 2>/dev/null || true
  rm -f "$PID"; echo stopped
}

case "${1:-}" in
  start) start ;;
  stop) stop ;;
  status) wallet check-health ;;
  *) echo "usage: $0 start|stop|status" >&2; exit 2 ;;
esac
