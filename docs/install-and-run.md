# Install and run

How to install Pukaar in Basecamp, run several profiles, upgrade from v0.2.4, what it costs and how to build from source. [Back to the README](../README.md).

This page is for anyone who wants to use Pukaar on a real machine. That means a resident, a steward or an admin of a shared community. You will install two packages, start or join a community and learn what to do when something goes wrong.

## Prerequisites

- A Mac with Apple silicon, or a 64-bit Linux computer (Intel or AMD, or ARM). Intel Macs and Windows are not supported.
- [Logos Basecamp 0.3.1](https://github.com/logos-co/logos-basecamp/releases/tag/0.3.1) installed.
- An internet link.
- The community id, if you are joining a community. The admin gives it to you.

The [Build from source](#build-from-source) section at the end lists the extra tools that you need only to build from source.

## Run Pukaar in Basecamp

1. Download `pukaar-core.lgx` and `pukaar-ui.lgx` from the [latest release](https://github.com/adysingh5711/pukaar/releases/latest). Check them first (see [Security](security.md)).
2. In Basecamp 0.3.1, open **Package Manager**, then click **Install Local Package**. Install the core package first, then the UI package.
3. Open Pukaar. The next step depends on your role.
   - To start a community, click **Start a new community**, fill in the form and click **Create community**.
   - To join a community, paste the community id under **Join**. Read your fingerprint aloud at the kiosk so the admin can approve you.
   - To bring back an exported identity on a new install, click **Restore your identity**.
4. Check that it worked. After you create or join a community, the Pukaar pages open and the sidebar does not say **offline**.

You can also add the Pukaar package source in Package Manager instead of step 1. The source is the URL in the README, under [Try it in Basecamp](../README.md#try-it-in-basecamp).

### What to expect

- A new community opens on an empty Issue Tracker. It has no reports until someone files one.
- A joining member sees **Waiting for community data** first. The app says that this can take a minute. If it lasts, check the community id.
- After that, a new member sees **Waiting for the admin to approve you** and the fingerprint. The member can report, meet and send messages only after an admin approves.
- Delivery keeps the network it was first started with. After you install a new Pukaar, quit Basecamp fully and start it again.

Pukaar talks over Delivery's `logos.dev` network, which needs no RLN membership. Every device of a community must run a Pukaar build on the same network. Builds before this one used `logos.test`, where Delivery 0.3.0 sends nothing until the profile holds a funded on-chain RLN membership.

### If something goes wrong

- The sidebar says **offline: messages aren't reaching the network**. Delivery takes Pukaar's messages but cannot get them out. Open Basecamp's log and look for `Failed to send message`. Then make sure that you have an internet link.
- Messages do not arrive after an upgrade. Quit Basecamp fully and start it again. Delivery keeps its old network until then.
- Two members cannot see each other. Make sure that every device runs a Pukaar build on the same network, `logos.dev`.
- Two people on one machine share one identity. Give each person their own profile, as shown below.
- Basecamp shows `Package does not contain variant for platform: darwin-x86_64`. Your computer is not supported. See [Which file do I download?](developing.md#which-file-do-i-download).

One Basecamp profile holds one Pukaar identity. To run several people on one machine, give each its own Basecamp data directory, side by side:

```bash
scripts/basecamp.sh default    # your normal Basecamp profile
scripts/basecamp.sh asha       # a separate profile (install Pukaar once in it)
```

`scripts/basecamp.sh` works on macOS only, because it starts the binary inside a `.app` bundle. It uses `/Applications/LogosBasecamp.app`, and `BASECAMP_APP` sets another bundle path. The `default` profile is `~/Library/Application Support/Logos/LogosBasecamp`. Each named profile is a directory in `PUKAAR_BASECAMP_DIR`, and the default is `~/.local/share/pukaar-basecamp`.

## Upgrade from v0.2.4

<details>
<summary>Upgrade steps</summary>

Pukaar v0.4.0 and later use event format v2. Events are signed under the domain `logos:pukaar:2\0`. Roles live in records on LEZ, not in events. The repository no longer has a test that replays a v0.2.4 log, so we have not confirmed that a v0.2.4 community carries over. Plan to start a new community.

1. In each Basecamp profile, install the core package of the latest release, then the UI package.
2. Quit Basecamp fully, then start it again.
3. Tell every member of the community to do the same steps.

</details>

## What it costs

A community pays no one to run Pukaar. It needs these items:

- A laptop for each member, with [Logos Basecamp 0.3.1](https://github.com/logos-co/logos-basecamp/releases/tag/0.3.1).
- One kiosk laptop, if the community wants one.
- An internet link. A relay for communities with no internet is not built yet.

Messages go over `logos.dev`, a Logos Delivery network for development. It needs no account, no domain and no database, and it charges no fee.

Writes to LEZ cost a fee. The app targets LEZ v0.4.1 (Testnet v0.4). The `pukaar_communities` program is not deployed there yet. Until it is, the chain features show: "the Pukaar program is not deployed on this chain yet". A member's LEZ account pays the fee, in the LEZ token, the coin of that chain. One LEZ is 10^9 lepta.

- A typical write costs about 0.0006 to 0.0012 LEZ. An anchor costs about 0.00068 LEZ.
- A write that the program refuses still pays the full gas that it declared, about 0.0045 LEZ.
- The app sends a write only when the balance is at least 0.0046 LEZ. It warns under 0.0106 LEZ.
- The team measured these fees on a local v0.4.1 chain. The public testnet can charge a different base fee.
- The public testnet has no faucet. An account that has never received anything has no funds to start with. A first transfer to it must name it by its initial key, which the Profile page shows. Or the person can bridge in with an L1 bridge deposit, which needs only the address. After the first funds arrive, a transfer by address works.
- Connection status on the Profile page shows the balance of your network account.
- A testnet can be reset, so an anchor lasts only as long as the testnet.

These items can cost money later. Their price is not known yet:

- On `logos.test`, the network for production communities, each laptop needs an RLN membership, a paid pass to send a set number of messages. The community can pay for all members.
- A write on a LEZ network with real value. There is no mainnet program yet.

Sync also uses data. In a community of 50 members, each laptop receives about 116 MB a day. In a community with four times as many members, each laptop receives about 16 times as much. The team keeps the technical cost notes in a separate report.

## Build from source

These tools are for developers only. See [Developing](developing.md#prerequisites) for the versions and the scripts.

- Rust, to run the rules tests.
- For the `pukaar_communities` program: Rust 1.98.1, Docker and `cargo-risczero` 3.0.5, to run `programs/pukaar_communities/build.sh`.
- For the older `pukaar_registry` program only: Docker, [`logos-scaffold`](https://github.com/logos-co/scaffold) (`cargo install logos-scaffold`, which provides `lgs`), and the RISC Zero toolchain (`rzup install rust`, `rzup install r0vm`).
- For the Basecamp modules: Nix with flakes.
- Hindi text in reports uses the system's Devanagari font, so a bare Linux kiosk should install `fonts-noto-core`.
