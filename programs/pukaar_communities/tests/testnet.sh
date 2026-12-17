#!/usr/bin/env bash
# Happy path of tests/local.sh on the PUBLIC LEZ testnet (v0.4.1). Every send is real and costs lepta. NEVER run by an agent.
#   I_APPROVE_TESTNET_WRITE=1 LEE_WALLET_PASSWORD=... PUKAAR_PROGRAM_ID=<header account id> tests/testnet.sh
#   LEE_WALLET_HOME_DIR     default: the testnet wallet home (made by the v0.4.1 wallet; its storage is encrypted)
#   LEE_WALLET_PASSWORD     required: the password of that wallet storage
#   PUKAAR_PROGRAM_ID       required: the header account id that `program-loader deploy` printed (without the Public/ prefix).
#                           The v0.3.1 deploy Gs1EWbwJKSBGRBiR7xasYtkrfCyUGJ52Vx4ASsDLooVK is gone (getAccount returns null): deploy again
#   PUKAAR_ZONE_ID          the zone to sign for (default the testnet's 52a0e231...1bcb): the runner and scripts/lez-testnet.sh refuse any other
#   PAYER                   required: a funded account of the wallet that pays and signs as the community creator (ids differ from v0.3.1)
#   FLOOR                   stop before a call that could leave the payer under this balance (default 4000000)
#   PROGRESS                one line per step (default ./.testnet-progress.txt)
# Member keys t1.. are throwaway keys derived from test seeds. Only t1 signs, so only t1 is imported.
# No negative tests: a failed tx pays its whole gas limit (the wallet config's gas_limit when the simulation reverts).
# The expected fees (EST of each step) are the ones measured on the local v0.4.1 chain, rounded up; the testnet base fee may be higher: `fin` rescales.
# The scenario stops at the first failed or unconfirmed call and never resends. One tx at a time.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
[ "${I_APPROVE_TESTNET_WRITE:-}" = 1 ] || { echo "set I_APPROVE_TESTNET_WRITE=1: this sends paid txs to the public testnet" >&2; exit 2; }
export LEE_WALLET_HOME_DIR="${LEE_WALLET_HOME_DIR:-/Users/aditya.s/Dev/Hackathons/logos-works/wallet-homes/testnet}"
case "$LEE_WALLET_HOME_DIR" in *testnet*) ;; *) echo "not the testnet wallet home" >&2; exit 1;; esac
: "${PUKAAR_PROGRAM_ID:?set PUKAAR_PROGRAM_ID to the header account id of the deployed program}"
: "${LEE_WALLET_PASSWORD:?set LEE_WALLET_PASSWORD}"
export PUKAAR_PROGRAM_ID LEE_WALLET_PASSWORD
export PUKAAR_ZONE_ID="${PUKAAR_ZONE_ID:-52a0e23142834d7fd34215a14622015982d3c0b2e5c0252a74addf9bb6671bcb}"
PAYER="${PAYER:?set PAYER to the funded v0.4.1 account id that pays and signs as community creator}"
export PUKAAR_PAYER="$PAYER"
FLOOR="${FLOOR:-4000000}"
PROGRESS="${PROGRESS:-$HERE/.testnet-progress.txt}"
GUARD="$HERE/../../scripts/lez-testnet.sh"
RUNNER="$HERE/runner/target/release/runner"
cd "$HERE"

PASS=0; SCALE=100; B0=0; HASH=""; INC=""; COMMUNITY=""
R() { "$RUNNER" "$@"; }
community() { R get-community "$COMMUNITY" "$@"; }
mem() { R get-member "$COMMUNITY" "$1"; }
bal() { "$GUARD" account get --account-id "Public/$PAYER" | sed -n 's/^Balance \([0-9]*\),.*/\1/p'; }
log() { echo "$*" | tee -a "$PROGRESS"; }
die() { log "FAIL $*"; log "=== $PASS PASS, 1 FAIL (community ${COMMUNITY:-none}, program $PUKAAR_PROGRAM_ID, balance $(bal))"; exit 1; }

# step NAME EST SIGNER ARGS..: send one instruction (at most 10 min), never resend. EST is the expected fee in lepta.
step() {
  local name=$1 est=$2 s=$3; shift 3
  BASE=$est; B0=$(bal); est=$(( est * SCALE / 100 ))
  [ $(( B0 - est )) -ge "$FLOOR" ] || die "$name: balance $B0 minus the expected fee $est would be under $FLOOR, not sent"
  OUT=$(PUKAAR_SIGNER=$s timeout 600 "$RUNNER" "$@" 2>&1) || true
  HASH=$(sed -n 's/^tx: //p' <<<"$OUT"); INC=$(sed -n 's/^included in block //p' <<<"$OUT")
  [ -n "$HASH" ] || die "$name: no tx hash, nothing was sent: $OUT"
}
# check NAME CMD PATTERN..: poll the chain every 20 s (30 times at most) until CMD prints every pattern (extended regex).
# If the runner saw the tx in a block, the state must match after 3 reads, else the tx failed.
check() {
  local name=$1 cmd=$2 out p ok t=0; shift 2
  while :; do
    out=$(eval "$cmd" 2>&1) || true; ok=1
    for p in "$@"; do grep -Eq -- "$p" <<<"$out" || ok=0; done
    [ $ok = 1 ] && return 0
    t=$((t+1))
    if [ $t -ge 30 ] || { [ -n "$INC" ] && [ $t -ge 3 ]; }; then die "$name tx=${HASH:0:10} included=${INC:-no}: state does not match /$*/: $out"; fi
    sleep 20
  done
}
# fin NAME: print the step line and learn the fee scale
fin() {
  local b1 fee pct; b1=$(bal); fee=$((B0 - b1)); PASS=$((PASS+1)); pct=$(( fee * 100 / BASE ))
  [ "$pct" -le "$SCALE" ] || SCALE=$pct   # a call dearer than expected makes every later estimate dearer
  log "PASS $1 tx=${HASH:0:10} before=$B0 after=$b1 fee=$fee"
}

: > "$PROGRESS"
[ -x "$RUNNER" ] || { echo "build the runner: cd runner && cargo build --release" >&2; exit 1; }
"$GUARD" check-health >/dev/null
CLOCK=$(R clock); log "start: clock=$CLOCK payer_balance=$(bal) program=$PUKAAR_PROGRAM_ID"
ID=()
for i in 1 2 3; do read -r KEY ACC < <(R member-key "t$i"); ID[$i]=$ACC; [ "$i" = 1 ] && K1=$KEY; done
"$GUARD" account import public --secret "$K1" >/dev/null 2>&1 || true   # a second import of the same key is refused: ignore

# ---- scenario: tests/local.sh without the negative tests ----
SALT=$(openssl rand -hex 32)
step create_community 1000000 "$PAYER" create-community "$SALT"
COMMUNITY=$(sed -n 's/^community_id: //p' <<<"$OUT"); log "community_id=$COMMUNITY"
check create_community 'community "$PAYER"' 'roster_len: 1,' 'key_epoch: 1,' "super_admins: \[Some\(\"$PAYER\"\), None\]" 'role: Admin,' 'status: Active,'
fin create_community

step approve_batch_3 1800000 "$PAYER" approve "$COMMUNITY" t1:resident:prof1:1 t2:resident:prof2:1 t3:resident:prof3:1 roster=1 keyring=keyring2
check approve_batch 'community' 'roster_len: 4,' 'keyring_cid: "keyring2"'
for i in 1 2 3; do check "approve_batch t$i" "mem t$i" 'role: Resident,' 'status: Active,' "profile_cid: \"prof$i\"" 'profile_version: 1,' 'last_req_nonce: 1 }'; done
fin approve_batch_3

step set_role_batch_1 1000000 "$PAYER" set-role "$COMMUNITY" t2:steward
check set_role_batch 'mem t2' 'role: Steward,' 'status: Active,'
check "set_role_batch t1 unchanged" 'mem t1' 'role: Resident,'
fin set_role_batch_1

step revoke_batch_1 1000000 "$PAYER" revoke "$COMMUNITY" t3 keyring=keyring3
check revoke_batch 'community' 'key_epoch: 2,' 'keyring_cid: "keyring3"' 'roster_len: 4,'
check "revoke_batch t3" 'mem t3' 'status: Removed,' 'revoked: Some'
fin revoke_batch_1

step set_profile_batch_2 1200000 "$PAYER" set-profile "$COMMUNITY" t1:prof1b:2 t2:prof2b:2
check "set_profile_batch t1" 'mem t1' 'profile_cid: "prof1b"' 'profile_version: 2,'
check "set_profile_batch t2" 'mem t2' 'profile_cid: "prof2b"' 'profile_version: 2,'
fin set_profile_batch_2

step set_details 800000 "$PAYER" set-details "$COMMUNITY" details2
check set_details 'community' 'details_cid: "details2"'; fin set_details
step set_places 800000 "$PAYER" set-places "$COMMUNITY" places2
check set_places 'community' 'places_cid: "places2"'; fin set_places
step set_keyring 800000 "$PAYER" set-keyring "$COMMUNITY" keyring4
check set_keyring 'community' 'keyring_cid: "keyring4"' 'key_epoch: 2,'; fin set_keyring

step super_admin_add 1000000 "$PAYER" super-add "$COMMUNITY" t2
check super_admin_add 'community' "super_admins: \[Some\(\"$PAYER\"\), Some\(\"${ID[2]}\"\)\]"
check "super_admin_add promotes t2" 'mem t2' 'role: Admin,'
fin super_admin_add
step super_admin_transfer 1000000 "$PAYER" super-transfer "$COMMUNITY" t1
check super_admin_transfer 'community' "super_admins: \[Some\(\"${ID[1]}\"\), Some\(\"${ID[2]}\"\)\]"
check "super_admin_transfer: A stays admin" 'mem "$PAYER"' 'role: Admin,' 'status: Active,'
fin super_admin_transfer
step super_admin_remove 800000 t1 super-remove "$COMMUNITY" t2
check super_admin_remove 'community' "super_admins: \[Some\(\"${ID[1]}\"\), None\]"
fin super_admin_remove

ROOT=$(openssl rand -hex 32)
step anchor 800000 t1 anchor "$COMMUNITY" "$ROOT" 5
check "anchor by active member t1" 'R get-checkpoint "$COMMUNITY" "$ROOT"' 'n_events: 5,'
fin anchor

log "=== $PASS PASS, 0 FAIL (community $COMMUNITY, program $PUKAAR_PROGRAM_ID, balance $(bal))"
