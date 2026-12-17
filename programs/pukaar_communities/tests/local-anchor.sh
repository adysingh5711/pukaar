#!/usr/bin/env bash
# tests/local-anchor.sh [--fast]: rebuild the guest (--fast: the native dev build, dev chain only), deploy it to the LOCAL LEZ v0.4.1 sequencer (scripts/lez-local.sh start), create a community, anchor twice as its
# first member, read the records back. Re-run after a sequencer wipe. Local dev chain only: never point this at the testnet wallet home.
#   LEE_WALLET_HOME_DIR  the local wallet home; LEE_WALLET_PASSWORD (default local-dev)
#   PAYER_T              the test member that pays and signs (default t9, funded at genesis)
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$HERE/tests/deploy.sh"
cd "$HERE"

wallet check-health >/dev/null
ELF=pukaar_communities.bin
if [ "${1:-}" = "--fast" ]; then ./build.sh --fast; ELF=pukaar_communities.fast.bin; else ./build.sh; fi   # the guest must be rebuilt on purpose: a host build does not do it
deploy_program "$ELF"

echo "--- create_community"
OUT=$("$RUNNER" create-community "$(openssl rand -hex 32)")
echo "$OUT"
COMMUNITY=$(echo "$OUT" | sed -n 's/^community_id: //p')
"$RUNNER" get-community "$COMMUNITY"
ROOT=$(openssl rand -hex 32)   # fresh root each run, so a re-run on a live chain does not collide

echo "--- anchor #1"
"$RUNNER" anchor "$COMMUNITY" "$ROOT" 5
"$RUNNER" get-checkpoint "$COMMUNITY" "$ROOT"
echo "--- anchor #2, same root (must not change state)"
"$RUNNER" anchor "$COMMUNITY" "$ROOT" 99 || echo "second anchor refused by the client or sequencer"
"$RUNNER" get-checkpoint "$COMMUNITY" "$ROOT"
