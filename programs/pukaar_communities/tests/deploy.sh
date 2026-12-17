# shellcheck shell=bash
# Sourced by tests/local.sh and tests/local-anchor.sh. Needs HERE (programs/pukaar_communities), a wallet on PATH, and LEE_WALLET_HOME_DIR
# and LEE_WALLET_PASSWORD of a LOCAL wallet (scripts/lez-local.sh start). The testnet wallet home is refused.
#   PAYER_T  the test member that pays (default t9, funded at genesis by scripts/lez-local.sh); PAYER is its account id
# Sets RUNNER (the debug runner), PAYER, and after `deploy_program`, HEADER = the program id.

export LEE_WALLET_HOME_DIR="${LEE_WALLET_HOME_DIR:-/Users/aditya.s/Dev/Hackathons/logos-works/wallet-homes/local-v0.4}"   # what scripts/lez-local.sh start creates
case "$LEE_WALLET_HOME_DIR" in *testnet*) echo "refusing the testnet wallet home" >&2; exit 1;; esac
# the home's own sequencer must be loopback too: a local-named home can point at the testnet
case "$(jq -r .sequencer.sequencer_addr "$LEE_WALLET_HOME_DIR/wallet_config.json")" in
  http://127.0.0.1[:/]*|http://localhost[:/]*|http://\[::1\][:/]*) ;;
  *) echo "refusing: $LEE_WALLET_HOME_DIR does not point at a loopback sequencer" >&2; exit 1;;
esac
export LEE_WALLET_PASSWORD="${LEE_WALLET_PASSWORD:-local-dev}"
( cd "$HERE/runner" && cargo build -q )
RUNNER="$HERE/runner/target/debug/runner"
read -r PAYER_KEY PAYER_ID < <("$RUNNER" member-key "${PAYER_T:-t9}")
PAYER="${PAYER:-$PAYER_ID}"
wallet account import public --secret "$PAYER_KEY" >/dev/null 2>&1 || true   # a second import of the same key is refused: ignore

# deploy_program ELF: one segment account per 96 KiB of the whole file (at most 20), plus the header account, as the
# program loader wants. The program id is the header account id, not the image id. The payer must be funded.
deploy_program() {
  local elf=$1 segs tag out i seg_ids=()
  segs=$(( ( $(wc -c < "$elf") + 98303 ) / 98304 ))
  new_account() { wallet account new public --label "$1" | sed -n 's/.*account_id Public\/\([A-Za-z0-9]*\) .*/\1/p'; }
  tag=$(date +%m%d-%H%M%S)   # wallet labels are unique, so each run gets a new copy
  HEADER=$(new_account "pukaar-communities-hdr-$tag")
  for i in $(seq 1 "$segs"); do seg_ids+=("Public/$(new_account "pukaar-communities-seg$i-$tag")"); done
  # no --immutable: the header stays updatable for bug fixes
  out=$(wallet program-loader deploy --elf "$elf" --header "Public/$HEADER" --segments "${seg_ids[@]}" --payer "Public/$PAYER" 2>&1) || { echo "$out" >&2; return 1; }
  grep "Program deployed" <<<"$out"
  export PUKAAR_PROGRAM_ID="$HEADER" PUKAAR_PAYER="$PAYER"
}
