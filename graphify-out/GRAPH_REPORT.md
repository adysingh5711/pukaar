# Graph Report - field-study  (2026-11-06)

## Corpus Check
- 135 files · ~1,015,655 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 23 file(s) not represented in the graph (top: (none) 7, .mdc 4, .qml 3)

## Summary
- 3012 nodes · 7631 edges · 175 communities (137 shown, 38 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 556 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `eb989ab3`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- rpc.rs
- queue/tests.rs
- ops/tests.rs
- profile.rs
- storage.rs
- src/tests.rs
- discovery.rs
- Queue
- PukaarCoreModule
- writes.rs
- records.rs
- chat.rs
- Node
- rules/src/lib.rs
- RuleError
- runner/src/main.rs
- Instruction
- ChatBook
- W
- lezkey.rs
- meet.rs
- roles.rs
- reducer.rs
- Store
- rust-lib/src/lib.rs
- tests/identity.rs
- Pukaar
- wallet.rs
- lifecycle.rs
- rules.rs
- person
- Effect
- plan
- pukaar_core/metadata.json
- Intent
- now_ms
- chatbook.rs
- propose
- Meetings
- tests/sync.rs
- fetch.rs
- src/sync.rs
- Fetched
- Role
- Rank
- Spel Framework template
- meet_job
- pukaar_ui/metadata.json
- cycle
- Wire
- Entry
- src/identity.rs
- event
- src/persist.rs
- LogosStore
- Key
- local.sh
- src/event.rs
- Meeting
- SiteFile
- .threads_json
- new_key
- Shared
- showcase.rs
- build.mjs
- queue.rs
- Key
- now
- testnet.sh
- History screen (resolved/closed archive)
- People screen (07-people.png)
- chain.rs
- super
- delivery_module
- joinreq.rs
- Convo
- Answer
- Kind
- chain
- DecodeError
- tests/persist.rs
- .send
- Chain
- chain_roles.rs
- convergence.rs
- Packages table
- Logos Official repository card
- build-lgx.sh
- WriteKind
- Board kanban columns (Reported, In progress, Resolved, Closed without fix)
- St
- review.rs
- Pukaar application (v0.4.0)
- .on_busy
- Env
- a_group_that_moved_takes_the_queue_hides_behind_the_new_one_and_other_members_follow_one_live_group
- Edit
- package.json
- local-anchor.sh
- Basecamp home screen (dark mode desktop app)
- Package Repositories settings page
- Package Repositories panel (download source, add repository, repository list)
- .link
- SigningKey
- Status
- Pukaar color logo (PNG)
- pukaar_logic
- LEZ chain
- A claim is not a closure
- Package Repositories settings page
- storage-direct.sh
- Signed per-author event log
- b58
- Resolved lock
- Package Manager screen (dark UI screenshot)
- Application catalog with category filters and search
- release.sh
- page.tsx
- SuperKind
- Reads
- grant
- lez-local.sh
- Logos module CMake build
- Profile links and profile presentation spec
- lez-testnet.sh
- Rules engine test workflow
- build.sh
- basecamp.sh
- check-core-lgx.sh
- demo.sh
- ui-shots.sh
- ui-shots-chain.sh
- window.sh
- vercel.json
- Repository layout
- Identity backup
- Places and change log
- Cost model (free today, future RLN and LEZ fees)
- Roadmap L1+, L2 and L3
- CI fuzz smoke job (60 s cargo-fuzz run)
- example_program_deployment_methods
- example_program_deployment_programs
- fastbuild
- lez-client-gen
- pukaar-registry
- layout.tsx
- AccountId
- compilerOptions
- Roster
- build
- Key
- .bring_up
- tick
- Home
- Scene.tsx
- Setting 1: Modern Housing & Urban Co-op (Current Active Shoot)
- devDependencies
- apply_anchor
- .new
- Member
- ClosureSteps.tsx
- Events
- Pointer
- .insert
- AGENTS.md
- README.md
- SendError
- Details
- restore_source

## God Nodes (most connected - your core abstractions)
1. `Node` - 129 edges
2. `RuleError` - 78 edges
3. `ChatBook` - 74 edges
4. `Queue` - 72 edges
5. `Pukaar` - 65 edges
6. `PukaarCoreModule` - 63 edges
7. `Meetings` - 47 edges
8. `Wire` - 41 edges
9. `now_ms()` - 40 edges
10. `Rank` - 40 edges

## Surprising Connections (you probably didn't know these)
- `join_request_passes_the_rules_and_both_signatures_verify()` --calls--> `keys()`  [INFERRED]
  programs/pukaar_sites/runner/src/main.rs → modules/pukaar_core/rust-lib/logic/src/joinreq.rs
- `main()` --calls--> `keys()`  [INFERRED]
  programs/pukaar_sites/runner/src/main.rs → modules/pukaar_core/rust-lib/logic/src/joinreq.rs
- `run()` --calls--> `keys()`  [INFERRED]
  programs/pukaar_sites/runner/src/main.rs → modules/pukaar_core/rust-lib/logic/src/joinreq.rs
- `user()` --calls--> `keys()`  [INFERRED]
  programs/pukaar_sites/runner/src/main.rs → modules/pukaar_core/rust-lib/logic/src/joinreq.rs
- `revoke_batch_rotates_the_key()` --calls--> `revoke()`  [INFERRED]
  programs/pukaar_sites/guest/src/tests.rs → modules/pukaar_core/rust-lib/logic/src/ops.rs

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Release pipeline** — docs_developing_release_process, github_workflows_ci_lgx_job, github_workflows_ci_version_job, docs_security_release_signing [INFERRED 0.75]
- **Pukaar bell logo variants** — modules_pukaar_ui_src_icons_pukaar_app_icon, public_brand_pukaar_logo_color_logo, public_brand_pukaar_logo_color_svg_logo, public_brand_pukaar_logo_logo, public_brand_pukaar_logo_svg_logo [INFERRED 0.85]
- **Two-key closure** — readme_two_key_closure, docs_features_two_key_closure, docs_how_it_works_fault_lifecycle [INFERRED 0.85]

## Communities (175 total, 38 thin omitted)

### Community 0 - "rpc.rs"
Cohesion: 0.10
Nodes (22): a_node_reads_roles_lists_and_identity_from_the_cache(), balance(), CLAIM_MARGIN_MS, claim_ms(), clock_ms(), FLOOR_LEPTA, get_account(), HttpRpc (+14 more)

### Community 1 - "queue/tests.rs"
Cohesion: 0.08
Nodes (66): sha256(), Poll, Included, Pending, Rejected, a_backup_overwrites_the_pointer_and_is_done_when_the_chain_shows_the_new_cid(), a_backup_that_the_chain_holds_already_is_not_sent_and_waits_for_funds_like_any_write(), a_bad_disk_copy_is_removed_and_a_peer_cid_cannot_leave_the_folder() (+58 more)

### Community 2 - "ops/tests.rs"
Cohesion: 0.08
Nodes (56): a_forged_or_unsolicited_decline_is_ignored(), a_join_and_an_inline_profile_reach_an_admin_who_approves_with_no_download(), a_join_request_is_signed_twice_and_kept(), a_member_page_has_the_profile_the_role_the_joining_time_and_the_pointer_state(), a_member_page_says_loading_none_or_removed(), a_member_queues_a_backup_pointer_and_a_stranger_does_not(), a_new_site_has_its_files_and_the_first_profile_behind_it(), a_picked_cover_goes_with_the_job_stays_on_edits_and_gives_way_to_the_github_card() (+48 more)

### Community 3 - "profile.rs"
Cohesion: 0.09
Nodes (30): About, ANNOUNCE_DOMAIN, Body, entries(), Keyring, keyring_from_bytes(), keyring_round_trip_and_epochs(), KEYRING_SCHEMA (+22 more)

### Community 4 - "storage.rs"
Cohesion: 0.10
Nodes (18): CHUNK, GRACE, keep_file(), keep_file_restores_or_removes(), MAX_EVENTS, MAX_OURS, merge_status(), MODULE (+10 more)

### Community 5 - "src/tests.rs"
Cohesion: 0.14
Nodes (24): A, a_backup_overwrites_the_same_record_of_the_member(), a_call_from_another_program_is_refused(), backup_acct(), backup_call(), clock_meta(), create_args(), create_site_negatives() (+16 more)

### Community 6 - "discovery.rs"
Cohesion: 0.12
Nodes (39): a_blob_that_does_not_match_the_chain_hash_is_not_used_and_is_fetched_again(), a_file_of_100_kb_comes_in_chunks_and_reassembles(), a_flood_of_requests_gets_few_answers(), a_join_request_and_an_announce_name_accounts_to_read(), a_keyring_entry_that_lies_about_its_key_is_ignored(), a_lying_author_account_is_rejected(), a_node_that_was_offline_gets_the_announces_it_missed_and_only_valid_newer_ones(), a_removal_reason_comes_from_details_and_must_match_its_hash() (+31 more)

### Community 7 - "Queue"
Cohesion: 0.10
Nodes (33): about_text(), anchor(), anchor_plan(), anchor_push(), anchor_read(), AnchorPlan, create_site(), join() (+25 more)

### Community 9 - "writes.rs"
Cohesion: 0.10
Nodes (43): Location, accounts_follow_the_runner_order(), anchor(), apply_place_op(), approve_batch(), approve_batch_names_the_requester_and_the_claims(), auth(), BATCH (+35 more)

### Community 10 - "records.rs"
Cohesion: 0.09
Nodes (22): parse(), sha(), ACCOUNT_ID_PREFIX, BACKUP, check_join_request(), CID_MAX, GATE_NATIVE, GATE_NFT (+14 more)

### Community 11 - "chat.rs"
Cohesion: 0.11
Nodes (46): list_of(), the_module_lists_read_with_float_times_and_either_wrapping(), active(), CALL, Chat, Group, chat_of(), Person (+38 more)

### Community 12 - "Node"
Cohesion: 0.08
Nodes (13): action_body(), body_text(), CONFIRM_WAIT_H, deadline(), fingerprint(), HEADS_TO_SETTLE, kind_name(), Node (+5 more)

### Community 13 - "rules/src/lib.rs"
Cohesion: 0.08
Nodes (31): apply(), apply_effect(), check_balance(), check_clock(), check_ed25519(), check_probe(), checkpoint_seed(), CLOCK_TOLERANCE_MS (+23 more)

### Community 14 - "RuleError"
Cohesion: 0.05
Nodes (40): RuleError, AlreadyAnchored, AlreadyMember, AlreadySuperAdmin, BadBalance, BadCid, BadJoinRequest, BadMerkle (+32 more)

### Community 15 - "runner/src/main.rs"
Cohesion: 0.15
Nodes (18): clock_ms(), Cx, hex32(), id_env(), join_request(), join_request_passes_the_rules_and_both_signatures_verify(), Keys, main() (+10 more)

### Community 16 - "Instruction"
Cohesion: 0.08
Nodes (33): by_hand(), Instruction, Anchor, ApproveBatch, CreateSite, Probe, Reserved, RevokeBatch (+25 more)

### Community 17 - "ChatBook"
Cohesion: 0.13
Nodes (12): AddrBody, after_our_restart_a_live_member_moves_the_group_and_when_all_restarted_the_lowest_with_a_new_address_does(), AskBody, ChatBook, .PREFIX, distinct(), drop_first(), Held (+4 more)

### Community 18 - "W"
Cohesion: 0.19
Nodes (18): a_removed_member_cannot_act_until_approved_again(), a_super_admin_adds_one_more_member_and_no_third(), adds_over_the_limit_keep_the_first(), claim(), mutual_removal_keeps_the_first(), non_admins_cannot_approve(), only_a_super_admin_grants_or_changes_the_admin_role(), profile_version_must_grow() (+10 more)

### Community 19 - "lezkey.rs"
Cohesion: 0.10
Nodes (24): build(), tampering_and_wrong_keys_are_refused(), ACCOUNT_B58, ACCOUNT_ID_PREFIX, derive_lez_secret(), h(), INFO, lez_account_id() (+16 more)

### Community 20 - "meet.rs"
Cohesion: 0.08
Nodes (34): a_bad_group_proposal_is_refused(), a_group_meeting_shows_each_answer_and_confirms_by_the_rule(), Act, Accept, Cancel, Decline, an_invitee_who_accepted_can_leave_and_only_their_part_ends(), BACKUP_INFO (+26 more)

### Community 21 - "roles.rs"
Cohesion: 0.22
Nodes (31): check_cid(), active_rank(), Actor, allow(), apply_approve(), apply_approve_site(), apply_create(), apply_revoke() (+23 more)

### Community 22 - "reducer.rs"
Cohesion: 0.11
Nodes (20): issue_json(), apply(), CheckpointRecord, Config, Issue, issue_of(), not_permitted(), Progress (+12 more)

### Community 23 - "Store"
Cohesion: 0.13
Nodes (11): Accept, Duplicate, Fork, New, Pending, Rejected, has_id(), hold() (+3 more)

### Community 24 - "rust-lib/src/lib.rs"
Cohesion: 0.07
Nodes (26): advance(), ANNOUNCE_REQ_EVERY, ANSWER_EVERY, chain_tick(), create_and_listen(), delivered(), delivered_once(), delivery_status() (+18 more)

### Community 25 - "tests/identity.rs"
Cohesion: 0.12
Nodes (25): import_identity(), import_into(), a_failed_import_writes_nothing(), a_peer_naming_a_later_seq_keeps_us_waiting(), a_restored_node_refuses_to_publish_until_its_history_is_back(), an_existing_v1_backup_still_imports(), blob(), export_then_import_restores_key_and_site() (+17 more)

### Community 26 - "Pukaar"
Cohesion: 0.09
Nodes (5): later(), meet_answer(), place(), Pukaar, read()

### Community 27 - "wallet.rs"
Cohesion: 0.08
Nodes (12): an_unreachable_node_is_an_error_not_a_hang(), GAS_LIMIT, imported_key_gives_the_account_of_lezkey(), POLL, seed_key(), SEND, SEND_RETRY_WAIT, SEND_TRIES (+4 more)

### Community 28 - "lifecycle.rs"
Cohesion: 0.12
Nodes (22): stage(), an_oversize_hindi_report_is_refused_and_nothing_is_inserted(), an_oversize_note_is_refused(), an_unanswered_report_has_no_ack_or_claim_time(), anchored_checkpoint_shows_in_timeline(), claim_reopen_claim_confirm(), finished_cards_carry_no_pending_next_step(), forbidden_transitions_are_inert_and_visible() (+14 more)

### Community 29 - "rules.rs"
Cohesion: 0.14
Nodes (24): A, acct(), approve_item_table(), ASHA, check_join_request_table(), create_args(), create_makes_the_creator_super_admin_and_first_member(), create_table() (+16 more)

### Community 30 - "person"
Cohesion: 0.22
Nodes (24): a_conversation_belongs_to_a_person_by_its_sender_and_the_file_keeps_everything(), a_group_is_listed_at_once_with_its_name_and_member_count_and_only_when_it_is_ours(), a_group_message_shows_who_sent_it_by_the_address_book_and_a_short_key_when_unknown(), a_group_that_someone_made_is_ours_once_a_member_we_know_is_in_it(), a_linked_conversation_without_a_message_is_not_in_the_chat_list_until_one_is_queued(), a_member_who_restarted_is_added_again_by_the_lowest_member_only(), a_member_who_restarts_before_their_add_commits_in_a_group_of_two_moves_the_group_at_once(), a_new_group_is_made_once_and_its_fresh_invites_do_not_move_it_again() (+16 more)

### Community 31 - "Effect"
Cohesion: 0.08
Nodes (23): Effect, Anchor, AnchorSigner, Approve, ApproveSite, BackupSigner, BalanceAtLeast, ClockIs (+15 more)

### Community 32 - "plan"
Cohesion: 0.17
Nodes (8): Ctx, Ctx<'a>, nonempty(), pda(), plan(), probe(), set_pointer(), super_admin()

### Community 33 - "pukaar_core/metadata.json"
Cohesion: 0.08
Nodes (27): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, codegen, rust, dependencies (+19 more)

### Community 34 - "Intent"
Cohesion: 0.11
Nodes (16): Intent, Anchor, Approve, Backup, CreateSite, Details, Places, Publish (+8 more)

### Community 35 - "now_ms"
Cohesion: 0.27
Nodes (6): flush(), id_reply(), now_ms(), queued(), queued_reply(), write_tick()

### Community 36 - "chatbook.rs"
Cohesion: 0.08
Nodes (20): a_new_conversation_takes_no_message_until_the_other_side_has_had_time_to_join(), ADDR_DOMAIN, AFTER, ANSWER_EVERY_MS, ASK_DOMAIN, ASK_EVERY_MS, ASKING_MS, FALLBACK_MS (+12 more)

### Community 37 - "propose"
Cohesion: 0.24
Nodes (19): a_clash_is_named_and_does_not_block_the_proposal(), a_custom_reminder_lead_is_kept_zero_means_none_and_too_long_is_refused(), a_custom_time_and_length_is_checked_and_carries_its_own_start_and_end(), a_decline_frees_the_slot_and_a_cancel_reaches_the_other_side(), a_description_is_checked_travels_in_the_proposal_and_shows_on_both_sides(), a_newer_summary_wins_and_an_old_one_is_ignored(), a_row_from_before_groups_reads_as_a_meeting_with_one_invitee(), a_stranger_a_forgery_and_the_wrong_reader_change_nothing() (+11 more)

### Community 38 - "Meetings"
Cohesion: 0.16
Nodes (5): check_desc(), check_len_ms(), Meetings, .PREFIX, Peer

### Community 39 - "tests/sync.rs"
Cohesion: 0.11
Nodes (8): checkpoint_signs_and_reproduces(), a_blob_is_kept_only_when_hash_and_signature_hold(), an_inline_profile_has_a_cap_and_a_bigger_file_is_not_a_blob(), announce(), blob_of(), every_message_kind_round_trips(), garbage_is_rejected(), size_limits_hold()

### Community 40 - "fetch.rs"
Cohesion: 0.10
Nodes (20): about_of(), ANNOUNCE_EVERY, clean(), clean_about(), DETAILS_SCHEMA, image_sha(), MAX_ABOUT, MAX_ANNOUNCE_ANSWERS (+12 more)

### Community 41 - "src/sync.rs"
Cohesion: 0.14
Nodes (18): ANSWERERS, BLOB_CHUNK, DELIVERY_CFG, heads_msg(), MAX_CHUNKS, MAX_FALLBACK, MAX_RESEND, MAX_WIRE_BYTES (+10 more)

### Community 42 - "Fetched"
Cohesion: 0.15
Nodes (5): Fetched, keep_newest(), newer(), save_announces(), Announce

### Community 43 - "Role"
Cohesion: 0.09
Nodes (21): parse_role(), role_code(), role_from_code(), TRIO, Role, Admin, Resident, Steward (+13 more)

### Community 44 - "Rank"
Cohesion: 0.20
Nodes (16): comment(), copy_all(), equip(), gossip(), node(), roles_key(), second_device(), Site (+8 more)

### Community 45 - "Spel Framework template"
Cohesion: 0.06
Nodes (40): Registry build and deploy on localnet, Release process (tag, CI, release.sh, index), Features role table, Super admin and admin notices, Private chat and meetings, Two-key closure feature, Merkle checkpoints anchored on LEZ, Fault lifecycle state machine (+32 more)

### Community 46 - "meet_job"
Cohesion: 0.13
Nodes (9): check_lead_min(), key_arg(), keys_arg(), meet(), meet_job(), meet_q(), meet_send(), mins_arg() (+1 more)

### Community 47 - "pukaar_ui/metadata.json"
Cohesion: 0.10
Nodes (20): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, dependencies, description, display_name (+12 more)

### Community 48 - "cycle"
Cohesion: 0.26
Nodes (8): account(), cycle(), fetch_cycle(), is_staff(), read_profile(), Store, sync_once(), takes_announce()

### Community 49 - "Wire"
Cohesion: 0.09
Nodes (16): Wire, AnnounceReq, BlobChunk, BlobReq, Busy, ChainPending, ChatAddr, ChatAsk (+8 more)

### Community 50 - "Entry"
Cohesion: 0.31
Nodes (11): build(), Entry, fetch_blob(), need_site(), open_ring(), prepare(), prepare_approve(), prepare_publish() (+3 more)

### Community 51 - "src/identity.rs"
Cohesion: 0.13
Nodes (8): cipher(), export_identity(), MIN_PASSWORD, NONCE, PREFIX, SALT, VERSION, short_password_is_rejected()

### Community 52 - "event"
Cohesion: 0.22
Nodes (9): Checkpoint, checkpoint_now(), CP_DOMAIN, cp_message(), leaf(), merkle_root(), n_events(), root_for() (+1 more)

### Community 53 - "src/persist.rs"
Cohesion: 0.20
Nodes (13): account_b58(), join_site(), leave(), LEFT, left_list(), load(), load_or_create_key(), remove_if_present() (+5 more)

### Community 54 - "LogosStore"
Cohesion: 0.22
Nodes (3): an_upload_is_kept_once_with_its_bytes_and_the_list_has_a_cap(), LogosStore, truthy()

### Community 55 - "Key"
Cohesion: 0.28
Nodes (3): Clashes, hit(), id_hex()

### Community 56 - "local.sh"
Cohesion: 0.24
Nodes (16): deploy(), expect(), fail(), LEE_WALLET_HOME_DIR, mem(), neg(), new_account(), NOW() (+8 more)

### Community 57 - "src/event.rs"
Cohesion: 0.11
Nodes (21): Body, Acknowledge, Checkpoint, ClaimResolved, CloseWontfix, Comment, Confirm, MarkDuplicate (+13 more)

### Community 58 - "Meeting"
Cohesion: 0.28
Nodes (3): Meeting, settle(), Step

### Community 59 - "SiteFile"
Cohesion: 0.27
Nodes (3): path_of(), SiteFile, .PREFIX

### Community 60 - ".threads_json"
Cohesion: 0.25
Nodes (7): a_thread_joins_the_old_and_new_conversations_and_ends_with_the_unsent_messages(), GroupQueued, Msg, ordered(), Queued, row(), thread_messages()

### Community 61 - "new_key"
Cohesion: 0.30
Nodes (12): new_key(), every_text_is_capped_on_receipt(), GOLDEN_REPORT, only_issue_events_and_checkpoints_are_bodies(), report(), round_trip(), size_limits(), tampered_byte_fails_signature() (+4 more)

### Community 62 - "Shared"
Cohesion: 0.17
Nodes (7): Link, Down, Listening, Open, Started, Starting, Shared

### Community 63 - "showcase.rs"
Cohesion: 0.06
Nodes (51): Shown, a_file_from_before_custom_covers_still_verifies_and_opens(), a_full_showcase_stays_far_under_the_fallback_cap(), a_github_fetch_fills_what_it_can_and_names_the_first_failure(), ANNOUNCE_DOMAIN, Body, build(), check() (+43 more)

### Community 64 - "build.mjs"
Cohesion: 0.24
Nodes (10): D(), figure1(), figure2(), frame(), HERE, L(), OUT, S() (+2 more)

### Community 65 - "queue.rs"
Cohesion: 0.13
Nodes (15): ApproveReq, claimed(), KEEP_DONE, LAND_WINDOW_MS, MAX_REJECTED, MAX_REQUESTS, PREP_WINDOW_MS, Prof (+7 more)

### Community 67 - "now"
Cohesion: 0.14
Nodes (9): err(), now(), on_wire(), publish(), publish_with(), save(), start_site(), wire_chain() (+1 more)

### Community 68 - "testnet.sh"
Cohesion: 0.29
Nodes (13): bal(), check(), die(), fin(), LEE_WALLET_HOME_DIR, log(), mem(), PUKAAR_PAYER (+5 more)

### Community 69 - "History screen (resolved/closed archive)"
Cohesion: 0.14
Nodes (14): History filters (search, place, status, when, only my reports), History screen (resolved/closed archive), History table grouped by month with closing notes, Anchored integrity banner with Open Integrity link, Nothing is deleted; issues can be reopened, SLA target breach warnings (acknowledged/fixed late), One-line description, minimal-effort reporting, Place picker list grouped by type with search and group filter (+6 more)

### Community 70 - "People screen (07-people.png)"
Cohesion: 0.15
Nodes (14): People screen (07-people.png), Members list with role chips and actions, Role hierarchy: Resident, Steward, Admin, Super admin, Super admin chip and Transfer super admin, Waiting for approval section with fingerprint, Places and Change log screen (08-places-change-log.png), Change log table (When, Place, Action, By, Reason), Nothing is deleted: retire/hide keeps signed history (+6 more)

### Community 71 - "chain.rs"
Cohesion: 0.17
Nodes (20): backup_pda(), check_version(), checkpoint_pda(), decode_backup(), decode_checkpoint(), decode_member(), decode_site(), decodes_the_real_site_account() (+12 more)

### Community 72 - "super"
Cohesion: 0.17
Nodes (4): anchor(), CheckpointRecord, anchor(), CheckpointRecord

### Community 73 - "delivery_module"
Cohesion: 0.18
Nodes (13): Checkpoint, CheckpointRecord PDAs, Content topic /pukaar/1/site-<site_hex>/proto, delivery_module, LEZ, Logos Basecamp 0.3.1, Peer device, pukaar_core (+5 more)

### Community 74 - "joinreq.rs"
Cohesion: 0.22
Nodes (7): built_request_parses_and_passes_the_rules(), check_decline(), DECLINE_DOMAIN, decline_message(), keys(), sign_decline(), sizes_are_162_and_290()

### Community 75 - "Convo"
Cohesion: 0.23
Nodes (6): a_member_is_added_once_and_goes_in_only_when_their_address_is_known_and_the_group_is_live(), advance(), Convo, group_convo(), Read, unread()

### Community 76 - "Answer"
Cohesion: 0.18
Nodes (10): Answer, Accepted, Declined, Left, Pending, Did, Accepted, Cancelled (+2 more)

### Community 77 - "Kind"
Cohesion: 0.17
Nodes (10): Body, distinct(), Kind, Accept, Cancel, Decline, Propose, ProposeGroup (+2 more)

### Community 78 - "chain"
Cohesion: 0.15
Nodes (18): at_most_one_refresh_per_ten_seconds(), role_is_the_newest_known_at_any_block(), a_displaced_branch_and_its_descendants_become_evidence(), an_event_for_another_site_is_rejected(), equivocation_is_caught(), held_ids(), lamport_must_increase_along_a_chain(), out_of_order_events_wait_then_apply() (+10 more)

### Community 79 - "DecodeError"
Cohesion: 0.22
Nodes (9): DecodeError, BadDomain, BadKey, BadSig, BadVersion, Malformed, TextTooLong, TooLarge (+1 more)

### Community 80 - "tests/persist.rs"
Cohesion: 0.18
Nodes (3): canonical(), save_then_load_gives_the_same_state(), view()

### Community 81 - ".send"
Cohesion: 0.21
Nodes (19): a_backup_has_negatives(), a_stale_or_future_clock_claim_fails(), a_wrong_member_pda_is_refused(), anchor_needs_an_active_member(), approve_batch_negatives(), approve_batch_writes_members_and_site(), auth(), Chain (+11 more)

### Community 82 - "Chain"
Cohesion: 0.16
Nodes (5): Chain, key(), now_ms(), people_lists_have_the_shape_of_main_qml(), refresh_fills_the_roster()

### Community 83 - "chain_roles.rs"
Cohesion: 0.33
Nodes (8): a_checkpoint_from_a_non_member_is_rejected_too(), a_resident_who_is_not_the_reporter_votes_and_staff_do_not(), an_author_who_was_not_a_member_at_the_chain_block_is_rejected_and_kept(), as_rank(), only_staff_acknowledge_claim_and_close(), report(), the_chain_block_decides_not_the_arrival_time(), why()

### Community 84 - "convergence.rs"
Cohesion: 0.38
Nodes (5): a_forked_author_converges_to_one_branch_in_any_delivery_order(), any_delivery_order_gives_the_same_state(), random_action(), replay(), Rng

### Community 85 - "Packages table"
Cohesion: 0.18
Nodes (11): Categories sidebar, Install action per package, Install Local Package button, Logos Official repository group, Manage Repositories button, Package Manager UI screen, Package search bar (Cmd+K), Package source indicator (GitHub and local folder icons) (+3 more)

### Community 86 - "Logos Official repository card"
Cohesion: 0.24
Nodes (11): Add a repository URL input and Add button, DEFAULT badge, Download source dropdown (Any), Enabled toggle, Logos Official repository card, Package Repositories panel, Pukaar repository card, Refresh button (+3 more)

### Community 87 - "build-lgx.sh"
Cohesion: 0.40
Nodes (8): busy(), fail(), heartbeat(), out(), run_module(), say(), build-lgx.sh script, status()

### Community 88 - "WriteKind"
Cohesion: 0.20
Nodes (9): WriteKind, Anchor, Approve, CreateSite, Revoke, SetProfile, SetRole, SetSite (+1 more)

### Community 89 - "Board kanban columns (Reported, In progress, Resolved, Closed without fix)"
Cohesion: 0.22
Nodes (10): Board kanban columns (Reported, In progress, Resolved, Closed without fix), Older fixed issues, nothing deleted (History link), Overdue and unacknowledged warnings on report cards, Sidebar nav (Board, Report, History, People, Places) with ward selector and delivery status, Report detail side panel with steward actions, Not available to you explainer for disabled actions, Why it isn't closed yet: 3-step closure checklist, Reporter confirmation flow (Confirm it's fixed or Reopen with reason) (+2 more)

### Community 91 - "St"
Cohesion: 0.22
Nodes (9): St, Done, Held, Landed, Preparing, Queued, Rejected, Sending (+1 more)

### Community 92 - "review.rs"
Cohesion: 0.56
Nodes (7): acct(), an_admin_cannot_lock_a_member_out_with_a_huge_profile_version(), an_anchor_signer_key_must_be_the_key_of_the_member(), h(), item(), NOW, site()

### Community 93 - "Pukaar application (v0.4.0)"
Cohesion: 0.36
Nodes (9): Add Application modal (Pukaar), Applications gallery screen, Delivery Module (v0.4.0), libp2p Networking Module (v1.1.0, optional), Optional Packages section, Pukaar application (v0.4.0), Required Packages section (1/5 installed), RLN Module (v0.12.0, optional) (+1 more)

### Community 94 - ".on_busy"
Cohesion: 0.39
Nodes (3): BusyBody, Signed, Signed<T>

### Community 95 - "Env"
Cohesion: 0.16
Nodes (11): ChainWriter, confirm(), effect_on_chain(), Env, KeyState, Failed, Ready, Unknown (+3 more)

### Community 97 - "Edit"
Cohesion: 0.36
Nodes (8): known_place(), Place, Add, Edit, Remove, Restore, Retire, reason_text()

### Community 98 - "package.json"
Cohesion: 0.09
Nodes (22): eslint, eslint-config-next, react-dom, tailwindcss, @tailwindcss/turbopack, @types/node, @types/react, @types/react-dom (+14 more)

### Community 99 - "local-anchor.sh"
Cohesion: 0.38
Nodes (6): deploy(), LEE_WALLET_HOME_DIR, new_account(), PUKAAR_PAYER, PUKAAR_PROGRAM_ID, local-anchor.sh script

### Community 100 - "Basecamp home screen (dark mode desktop app)"
Cohesion: 0.43
Nodes (7): Basecamp home screen (dark mode desktop app), Discover Applications card, Logos Basecamp alpha branding, Manage Packages card, Search bar with Cmd+K shortcut, Left icon sidebar navigation rail, Welcome to Basecamp heading

### Community 101 - "Package Repositories settings page"
Cohesion: 0.43
Nodes (7): Add repository URL form, App icon sidebar, Download source selector, Logos Official repository card, Package Repositories settings page, Package Repositories settings screenshot, Settings sections navigation

### Community 102 - "Package Repositories panel (download source, add repository, repository list)"
Cohesion: 0.38
Nodes (7): Add a repository URL input (logos-repo.json index) with Add button, Applications entry in left icon rail, Logos Official repository entry (default, enabled), Package Repositories panel (download source, add repository, repository list), Pukaar repository entry (enabled, civic fault reports), Settings - Package Repositories screenshot (dark mode Logos app), Settings sections sidebar (Dashboard, Apps Inspector, Module Inspector, Package Repositories)

### Community 105 - "Status"
Cohesion: 0.33
Nodes (6): Status, Cancelled, Confirmed, Declined, status_of(), Proposed

### Community 106 - "Pukaar color logo (PNG)"
Cohesion: 0.47
Nodes (6): Pukaar app icon (bell, orange-magenta gradient, 256px), Pukaar color logo (PNG), Pukaar color logo (SVG), Pukaar mono logo (PNG, dark bell), Pukaar mono logo (SVG, dark bell), Pukaar bell mark (hanging bell on chain link, calling/alert metaphor)

### Community 107 - "pukaar_logic"
Cohesion: 0.33
Nodes (6): pukaar_core, pukaar_logic, pukaar_logic-fuzz, pukaar_sites_guest, pukaar_sites_rules, pukaar_sites_runner

### Community 108 - "LEZ chain"
Cohesion: 0.60
Nodes (6): Built on Logos (shared data spine), Chat module, Delivery module, LEZ chain, Pukaar (app layer), Storage module

### Community 109 - "A claim is not a closure"
Cohesion: 0.33
Nodes (6): A claim is not a closure, Dripping-tap fault report, Two keys to close a fault (Fig 1), Steward key, Isometric strongbox, Waiting slot (Fix claimed)

### Community 110 - "Package Repositories settings page"
Cohesion: 0.40
Nodes (6): Add a repository URL input, Download source selector, Logos Official default repository entry, logos-repo.json index format, Package Repositories settings page, Package Repositories settings screenshot

### Community 111 - "storage-direct.sh"
Cohesion: 0.53
Nodes (5): log_after(), pid_of(), refuse_if_running(), storage-direct.sh script, since()

### Community 112 - "Signed per-author event log"
Cohesion: 0.40
Nodes (5): Signed per-author event log, Deterministic fork resolution, Upgrade from v0.2.4, Release history v0.1.0 to v0.4.0, Threat model

### Community 113 - "b58"
Cohesion: 0.32
Nodes (10): b58(), program(), a_failed_read_keeps_the_old_cache(), a_promoted_or_revoked_author_is_judged_by_the_newest_role(), a_site_that_is_not_on_the_chain_is_an_error(), acct(), edit(), Fake (+2 more)

### Community 114 - "Resolved lock"
Cohesion: 0.50
Nodes (5): Claimant key (no fit), Reporter key, Two resident keys (2 residents), Resolved lock, Return lane (Reopen)

### Community 115 - "Package Manager screen (dark UI screenshot)"
Cohesion: 0.60
Nodes (5): Categories sidebar filter, Install Local Package button, Package Manager screen (dark UI screenshot), Packages table (name, type, source, version, size, action), Types sidebar filter (core, ui_qml)

### Community 116 - "Application catalog with category filters and search"
Cohesion: 0.50
Nodes (5): Application catalog with category filters and search, Applications page (dark desktop app store), Find Pukaar app store screenshot, Install and manage applications flow, Pukaar app tile (PU icon, Install badge)

### Community 117 - "release.sh"
Cohesion: 0.60
Nodes (3): die(), json(), release.sh script

### Community 118 - "page.tsx"
Cohesion: 0.17
Nodes (19): themes, CallCard(), Marquee(), StateChip(), tone, campImages, closure, faq (+11 more)

### Community 119 - "SuperKind"
Cohesion: 0.50
Nodes (4): SuperKind, Add, Remove, Transfer

### Community 120 - "Reads"
Cohesion: 0.25
Nodes (3): Blob, read_site(), Reads

### Community 121 - "grant"
Cohesion: 0.26
Nodes (13): parse_id(), backup_push(), drop_held(), grant(), push_staff_name(), reject(), revoke(), send_batch() (+5 more)

### Community 122 - "lez-local.sh"
Cohesion: 0.50
Nodes (3): LEE_WALLET_HOME_DIR, LEZ_HOMES, lez-local.sh script

### Community 123 - "Logos module CMake build"
Cohesion: 0.67
Nodes (3): Tech stack (Rust, Nix, Delivery, Qt 6 QML, LEZ), Logos module CMake build, PCSC framework link for wallet crate

### Community 124 - "Profile links and profile presentation spec"
Cohesion: 0.67
Nodes (3): Link confirmation chip flow, Profile links and profile presentation spec, Social link icon mapping

### Community 151 - "layout.tsx"
Cohesion: 0.15
Nodes (15): next, metadata, mono, RootLayout(), sans, serif, viewport, NotFound() (+7 more)

### Community 152 - "AccountId"
Cohesion: 0.20
Nodes (8): BackupPointer, GateConfig, GateMode, Attested, OnChain, NftGate, Site, TokenGate

### Community 153 - "compilerOptions"
Cohesion: 0.11
Nodes (18): compilerOptions, allowJs, esModuleInterop, incremental, isolatedModules, jsx, lib, module (+10 more)

### Community 155 - "build"
Cohesion: 0.26
Nodes (21): a_full_profile_fits_the_inline_cap(), a_v2_file_still_reads_and_a_new_file_is_v3(), announce_signs_verifies_and_rejects_tampering(), build(), Envelope, envelope_round_trip_for_site_key_and_admin_wrap(), first_profile_is_read_by_the_admin_then_gets_a_site_wrap(), fixed_test_vector() (+13 more)

### Community 156 - "Key"
Cohesion: 0.35
Nodes (8): add_site_wrap(), content_key(), decrypt(), encrypt(), open(), open_keyring(), SITE_ID, USER

### Community 157 - ".bring_up"
Cohesion: 0.26
Nodes (7): base(), Client, config_gets_own_data_dir_and_free_ports(), env_override_wins_and_bad_json_is_an_error(), node_config(), payload(), user_config_file()

### Community 159 - "Home"
Cohesion: 0.25
Nodes (8): react, Home(), i(), CopyField(), Props, Reveal(), Props, Section()

### Community 160 - "Scene.tsx"
Cohesion: 0.18
Nodes (9): Props, Scene(), Design notes, Museum of Civil Liberties, Offline Zcash, What both pages share, What Pukaar changes, What Pukaar takes (+1 more)

### Community 161 - "Setting 1: Modern Housing & Urban Co-op (Current Active Shoot)"
Cohesion: 0.14
Nodes (13): 1. Hero scene, 2. Broken streetlight in a lane, 3. Shared courtyard with a water tap, 4. Residents confirm the fix, 5. Steward at work, 6. Community meeting, 7. Texture / background art, 8. Open Graph image (+5 more)

### Community 162 - "devDependencies"
Cohesion: 0.22
Nodes (9): devDependencies, eslint, eslint-config-next, tailwindcss, @tailwindcss/turbopack, @types/node, @types/react, @types/react-dom (+1 more)

### Community 163 - "apply_anchor"
Cohesion: 0.39
Nodes (6): anchor_writes_once(), apply_anchor(), check_anchor(), CheckpointRecord, rec(), record_round_trip_is_168_bytes()

### Community 165 - "Member"
Cohesion: 0.17
Nodes (10): Attestation, Member, MemberStatus, Active, Removed, Notice, NoticeOutcome, Remove (+2 more)

### Community 166 - "ClosureSteps.tsx"
Cohesion: 0.53
Nodes (4): ClosureSteps(), pad(), Props, Shot()

### Community 167 - "Events"
Cohesion: 0.31
Nodes (5): CALL, Events, STATUS, value_of(), wait_or_cancel()

### Community 168 - "Pointer"
Cohesion: 0.50
Nodes (4): Pointer, Details, Keyring, Places

### Community 169 - ".insert"
Cohesion: 0.27
Nodes (3): blob_path(), load_blob(), save_blob()

### Community 172 - "SendError"
Cohesion: 0.38
Nodes (6): lost_node(), send_queue(), SendError, Refused, Retry, a_message_delivery_did_not_answer_stays_queued_with_everything_after_it()

### Community 174 - "restore_source"
Cohesion: 0.40
Nodes (4): BackupSource, restore_source(), a_restore_takes_the_cid_from_the_chain_and_a_typed_cid_only_as_a_fallback(), pointer()

## Ambiguous Edges - Review These
- `libp2p Networking Module (v1.1.0, optional)` → `Pukaar application (v0.4.0)`  [AMBIGUOUS]
  public/images/source-09-install-pukaar.png · relation: conceptually_related_to
- `Pukaar application (v0.4.0)` → `RLN Module (v0.12.0, optional)`  [AMBIGUOUS]
  public/images/source-09-install-pukaar.png · relation: conceptually_related_to

## Knowledge Gaps
- **653 isolated node(s):** `name`, `display_name`, `version`, `type`, `interface` (+648 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 990 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **38 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **What is the exact relationship between `libp2p Networking Module (v1.1.0, optional)` and `Pukaar application (v0.4.0)`?**
  _Edge tagged AMBIGUOUS (relation: conceptually_related_to) - confidence is low._
- **Why does `Node` connect `Node` to `rpc.rs`, `profile.rs`, `discovery.rs`, `Queue`, `writes.rs`, `chat.rs`, `reducer.rs`, `rust-lib/src/lib.rs`, `tests/identity.rs`, `Pukaar`, `lifecycle.rs`, `now_ms`, `Fetched`, `meet_job`, `Wire`, `src/identity.rs`, `event`, `src/persist.rs`, `Shared`, `showcase.rs`, `now`, `tests/persist.rs`, `chain_roles.rs`, `convergence.rs`, `Edit`, `grant`?**
  _High betweenness centrality (0.103) - this node is a cross-community bridge._
- **What connects `name`, `display_name`, `version` to the rest of the system?**
  _653 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `rpc.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09885057471264368 - nodes in this community are weakly interconnected._
- **What is the exact relationship between `Pukaar application (v0.4.0)` and `RLN Module (v0.12.0, optional)`?**
  _Edge tagged AMBIGUOUS (relation: conceptually_related_to) - confidence is low._
- **Why does `Queue` connect `Queue` to `queue.rs`, `ops/tests.rs`, `Key`, `Edit`, `queue/tests.rs`, `now_ms`, `meet_job`, `Entry`, `rust-lib/src/lib.rs`, `grant`, `tick`, `Env`?**
  _High betweenness centrality (0.043) - this node is a cross-community bridge._
- **Should `queue/tests.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07545863620629976 - nodes in this community are weakly interconnected._