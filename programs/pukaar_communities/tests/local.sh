#!/usr/bin/env bash
# Scenario and negative tests for pukaar_communities on the LOCAL LEZ v0.4.1 sequencer (127.0.0.1:3040, scripts/lez-local.sh start).
# Deploys a new copy of the program, then drives every instruction and reads the state back after each call.
#   tests/local.sh [--rebuild|--fast]   --rebuild runs the slow Docker guest build; --fast the native dev build
#   (pukaar_communities.fast.bin, dev chain only); the default reuses ./pukaar_communities.bin
#   LEE_WALLET_HOME_DIR  the local wallet home (the testnet home is refused); LEE_WALLET_PASSWORD (default local-dev)
#   GAS_LIMIT            wallet gas_limit during the scenario (default 500000), restored on exit
#   PAYER_T              the test member that pays and signs as community creator (default t9, funded at genesis)
# Test members t1..t5 (Pukaar seed = N repeated, LEZ secret derived from it) are imported into the local wallet.
# The txs run one after another: each one is paid and co-signed by the same payer, so its nonce needs the last block.
# A tx that fails in the program must still land and pay (the runner allows a reverting simulation): see `neg`.
# Prints PASS or FAIL per step. Exits non-zero if any step fails.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$HERE/tests/deploy.sh"
cd "$HERE"

wallet check-health >/dev/null
ELF=pukaar_communities.bin
if [ "${1:-}" = "--rebuild" ]; then ./build.sh; fi
if [ "${1:-}" = "--fast" ]; then ./build.sh --fast; ELF=pukaar_communities.fast.bin; fi
[ -f "$ELF" ] || { echo "no $ELF: run with --rebuild or --fast" >&2; exit 1; }
[ -z "$(find guest/src guest/Cargo.toml rules/src rules/Cargo.toml -newer "$ELF" -print -quit)" ] ||
  echo "WARNING: the sources are newer than $ELF, run with --rebuild or --fast"
deploy_program "$ELF"

# ---- test members: import their LEZ secrets (a second import of the same key is harmless) ----
ID=()
for i in 1 2 3 4 5; do
  read -r KEY ACC < <("$RUNNER" member-key "t$i")
  wallet account import public --secret "$KEY" >/dev/null 2>&1 || true
  ID[$i]=$ACC
done

# ---- the wallet's gas_limit is the budget a tx is simulated within, and a tx that fails in the program pays all of it (8 lepta per
# gas at the minimum base fee). A lower one makes the failed txs cheaper. Local home only, restored on exit. ----
OLD_GAS=$(wallet config get gas_limit | awk 'END{print $NF}')
trap 'wallet config set gas_limit "$OLD_GAS" >/dev/null' EXIT
wallet config set gas_limit "${GAS_LIMIT:-500000}" >/dev/null

# ---- helpers ----
PASS=0; FAIL=0; FEES=()
R() { "$RUNNER" "$@"; }
community() { R get-community "$COMMUNITY" "$@"; }
mem() { R get-member "$COMMUNITY" "$1"; }
snap() { community; for u in "$PAYER" t1 t2 t3 t4 t5; do mem "$u"; done; }
pass() { echo "PASS $1${2:+ ($2)}"; PASS=$((PASS+1)); }
fail() { echo "FAIL $1: $2"; FAIL=$((FAIL+1)); }
# expect NAME OUTPUT PATTERN..: every pattern (extended regex) must be in OUTPUT
expect() {
  local name=$1 out=$2 p; shift 2
  for p in "$@"; do
    grep -Eq -- "$p" <<<"$out" || { fail "$name" "missing /$p/"; sed 's/^/    /' <<<"$out"; return; }
  done
  pass "$name" "fee=${FEE:-?}"
}
# tx SIGNER ARGS..: send one instruction as SIGNER; sets OUT and FEE
tx() { local s=$1; shift; OUT=$(PUKAAR_SIGNER=$s timeout 120 "$RUNNER" "$@" 2>&1) || true; FEE=$(sed -n 's/^fee=//p' <<<"$OUT"); }
# neg NAME SIGNER ARGS..: the tx must land and pay a fee, and the state must not change
neg() {
  local name=$1 s=$2 before after; shift 2
  before=$(snap); tx "$s" "$@"; after=$(snap)
  if [ "$before" != "$after" ]; then fail "neg $name" "state changed"; diff <(echo "$before") <(echo "$after") | head -5
  elif [ "${FEE:-0}" -le 0 ]; then fail "neg $name" "no fee, the tx did not land: $OUT"
  else pass "neg $name" "state unchanged, fee=$FEE"; FEES+=("$name=$FEE"); fi
}
NOW() { R clock; }

# ---- scenario ----
echo "--- 1. create_community"
SALT=$(openssl rand -hex 32)
tx "$PAYER" create-community "$SALT"
COMMUNITY=$(sed -n 's/^community_id: //p' <<<"$OUT")
expect "create_community" "$(community "$PAYER")" 'roster_len: 1,' 'key_epoch: 1,' "super_admins: \[Some\(\"$PAYER\"\), None\]" 'role: Admin,' 'status: Active,'

echo "--- 2. approve_batch: three members with profiles"
tx "$PAYER" approve "$COMMUNITY" t1:resident:prof1:1 t2:resident:prof2:1 t3:resident:prof3:1 roster=1 keyring=keyring2
expect "approve_batch community" "$(community)" 'roster_len: 4,' 'keyring_cid: "keyring2"'
for i in 1 2 3; do
  expect "approve_batch t$i" "$(mem "t$i")" 'role: Resident,' 'status: Active,' "profile_cid: \"prof$i\"" 'profile_version: 1,' 'last_req_nonce: 1 }'
done

echo "--- 3. set_role_batch: t2 resident to steward"
tx "$PAYER" set-role "$COMMUNITY" t2:steward
expect "set_role_batch t2" "$(mem t2)" 'role: Steward,' 'status: Active,'
expect "set_role_batch t1 unchanged" "$(mem t1)" 'role: Resident,'

echo "--- 4. revoke_batch: t3, key_epoch+1 and a new keyring"
tx "$PAYER" revoke "$COMMUNITY" t3 keyring=keyring3
expect "revoke_batch community" "$(community)" 'key_epoch: 2,' 'keyring_cid: "keyring3"' 'roster_len: 4,'
expect "revoke_batch t3" "$(mem t3)" 'status: Removed,' 'revoked: Some'

echo "--- 5. set_profile_batch: t1 and t2, version grows"
tx "$PAYER" set-profile "$COMMUNITY" t1:prof1b:2 t2:prof2b:2
expect "set_profile_batch t1" "$(mem t1)" 'profile_cid: "prof1b"' 'profile_version: 2,'
expect "set_profile_batch t2" "$(mem t2)" 'profile_cid: "prof2b"' 'profile_version: 2,'

echo "--- 6. set_details, set_places, set_keyring"
tx "$PAYER" set-details "$COMMUNITY" details2; expect "set_details" "$(community)" 'details_cid: "details2"'
tx "$PAYER" set-places "$COMMUNITY" places2; expect "set_places" "$(community)" 'places_cid: "places2"'
tx "$PAYER" set-keyring "$COMMUNITY" keyring4; expect "set_keyring" "$(community)" 'keyring_cid: "keyring4"' 'key_epoch: 2,'

echo "--- negative tests: each tx lands, pays its fee, and leaves the state unchanged"
neg "non-admin approves"          t1 approve "$COMMUNITY" t4:resident:prof4:1 roster=4
neg "profile version not growing" "$PAYER" set-profile "$COMMUNITY" t1:profx:2
neg "wrong PDA"                   "$PAYER" set-profile "$COMMUNITY" t1:profy:3 bad=pda
neg "stale roster_len"            "$PAYER" approve "$COMMUNITY" t4:resident:prof4:1 roster=1
neg "clock claim too old"         "$PAYER" set-details "$COMMUNITY" detailsz now=$(( $(NOW) - 1000000 ))
neg "bad item in set_profile_batch" "$PAYER" set-profile "$COMMUNITY" t1:prof1c:3 t2:prof2c:2
neg "bad item in approve_batch"   "$PAYER" approve "$COMMUNITY" t4:resident:prof4:1 t1:resident:prof1d:3 roster=4

echo "--- 7. super admins: add t2, transfer A to t1, t1 removes t2"
tx "$PAYER" super-add "$COMMUNITY" t2
expect "super_admin_add" "$(community)" "super_admins: \[Some\(\"$PAYER\"\), Some\(\"${ID[2]}\"\)\]"
expect "super_admin_add promotes t2" "$(mem t2)" 'role: Admin,'
tx "$PAYER" super-transfer "$COMMUNITY" t1
expect "super_admin_transfer" "$(community)" "super_admins: \[Some\(\"${ID[1]}\"\), Some\(\"${ID[2]}\"\)\]"
expect "super_admin_transfer: A stays admin" "$(mem "$PAYER")" 'role: Admin,' 'status: Active,'
tx t1 super-remove "$COMMUNITY" t2
expect "super_admin_remove" "$(community)" "super_admins: \[Some\(\"${ID[1]}\"\), None\]"

neg "admin revokes a super admin" "$PAYER" revoke "$COMMUNITY" t1 keyring=keyring5

echo "--- 8. anchor as an active member"
ROOT=$(openssl rand -hex 32)
tx t1 anchor "$COMMUNITY" "$ROOT" 5
expect "anchor by active member t1" "$(R get-checkpoint "$COMMUNITY" "$ROOT")" 'n_events: 5,'
for who in t5 t3; do   # t5 never joined, t3 was revoked
  ROOT=$(openssl rand -hex 32)
  neg "anchor by $who (non-member / removed)" "$who" anchor "$COMMUNITY" "$ROOT" 9
  expect "anchor by $who wrote no checkpoint" "$(R get-checkpoint "$COMMUNITY" "$ROOT")" 'no record'
done

echo "--- 9. backup pointer: made by the first backup, overwritten at the same address by the next"
tx t1 set-backup "$COMMUNITY" backupone
expect "set_backup makes the record" "$(R get-backup "$COMMUNITY" t1)" 'cid: "backupone"' 'rev: 1,'
tx t1 set-backup "$COMMUNITY" backuptwo
expect "set_backup overwrites the same record" "$(R get-backup "$COMMUNITY" t1)" 'cid: "backuptwo"' 'rev: 2,'
neg "backup by a non-member" t5 set-backup "$COMMUNITY" backupx
expect "backup by a non-member wrote no pointer" "$(R get-backup "$COMMUNITY" t5)" 'None'

echo "--- failed-tx fees at gas_limit ${GAS_LIMIT:-500000} (lepta): ${FEES[*]}"
echo "=== $PASS PASS, $FAIL FAIL (community $COMMUNITY, program $HEADER)"
[ "$FAIL" -eq 0 ]
