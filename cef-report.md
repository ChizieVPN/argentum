# CEF build report

- commit: `2506f2a90902099fb96c08e681de400d6b119e2f`
- date: 2026-12-25T19:48:00Z
- core tests exit: **0**
- core clippy exit: **101**
- ui (clippy) exit: **0**
- shell (clippy) exit: **0**
- shell (build/link) exit: **0**
- rustfmt exit: **0**

## core
```
test chrome_import::tests::html_tracks_folder_nesting ... ok
test chrome_import::tests::html_without_bookmarks_is_empty_not_an_error ... ok
test chrome_import::tests::json_errors_are_reported ... ok
test chrome_import::tests::json_converts_dates ... ok
test chrome_import::tests::json_imports_the_bar_and_other_bookmarks ... ok
test chrome_import::tests::json_keeps_folders ... ok
test chrome_import::tests::json_skips_empty_urls_and_uses_the_url_as_title ... ok
test containers::tests::colour_hex_is_lowercase_rrggbb ... ok
test containers::tests::creating_a_container_with_an_existing_name_returns_the_existing_id ... ok
test containers::tests::default_session_is_unnamed_and_uncoloured ... ok
test containers::tests::defaults_ship_personal_and_work ... ok
test containers::tests::removed_containers_disappear_from_lookups ... ok
test containers::tests::ids_are_never_reused_after_removal ... ok
test containers::tests::empty_store_has_only_the_default_session ... ok
test containers::tests::storage_keys_are_unique_per_container ... ok
test history::tests::empty_urls_are_ignored ... ok
test history::tests::empty_queries_and_zero_limits_return_nothing ... ok
test history::tests::host_matches_outrank_url_matches_outrank_title_matches ... ok
test history::tests::entries_can_be_removed_and_cleared ... ok
test history::tests::fresher_pages_rank_higher_at_equal_visits ... ok
test history::tests::more_visits_rank_higher_at_equal_freshness ... ok
test history::tests::limit_is_respected ... ok
test history::tests::oldest_entries_are_evicted_first ... ok
test history::tests::recording_a_visit_stores_url_host_and_title ... ok
test history::tests::repeated_visits_merge_into_one_entry ... ok
test history::tests::ties_are_broken_deterministically_by_url ... ok
test shortcuts::tests::ctrl_t_opens_a_tab_on_windows_and_linux ... ok
test history::tests::search_is_case_insensitive_and_ignores_surrounding_space ... ok
test shortcuts::tests::display_reads_like_chrome ... ok
test shortcuts::tests::every_action_has_a_shortcut_on_every_platform ... ok
test shortcuts::tests::mac_keeps_ctrl_tab_for_tab_cycling ... ok
test shortcuts::tests::mac_uses_cmd_instead_of_ctrl ... ok
test shortcuts::tests::modifiers_match_exactly ... ok
test shortcuts::tests::platform_detection_returns_a_real_platform ... ok
test tabs::tests::a_tab_can_move_to_another_container ... ok
test tabs::tests::background_tab_becomes_active_when_strip_is_empty ... ok
test tabs::tests::background_tab_keeps_the_current_one_active ... ok
test tabs::tests::background_tabs_keep_their_container ... ok
test tabs::tests::closed_stack_is_capped ... ok
test tabs::tests::closed_tabs_can_be_reopened ... ok
test tabs::tests::closing_the_last_tab_focuses_the_left_neighbour ... ok
test tabs::tests::closing_the_active_tab_focuses_the_right_neighbour ... ok
test tabs::tests::closing_the_only_tab_leaves_no_active_tab ... ok
test tabs::tests::cycling_wraps_around_in_both_directions ... ok
test tabs::tests::duplicate_copies_the_url_in_the_background ... ok
test tabs::tests::new_manager_is_empty ... ok
test tabs::tests::new_tabs_never_land_between_pinned_tabs ... ok
test tabs::tests::open_activates_the_new_tab ... ok
test tabs::tests::pinned_and_unpinned_blocks_do_not_mix_when_dragging ... ok
test tabs::tests::pinned_tabs_move_to_the_start ... ok
test tabs::tests::tabs_can_be_opened_in_a_container ... ok
test tabs::tests::tabs_can_be_reordered ... ok
test tabs::tests::tabs_default_to_the_unnamed_session ... ok
test tabs::tests::titles_fall_back_to_the_url ... ok
test tabs::tests::unknown_ids_are_rejected ... ok
test url_bar::tests::bare_domains_get_https ... ok
test url_bar::tests::empty_input_does_nothing ... ok
test url_bar::tests::engines_round_trip_through_their_names ... ok
test url_bar::tests::explicit_scheme_is_kept ... ok
test url_bar::tests::localhost_and_ips_get_http ... ok
test url_bar::tests::question_mark_forces_a_search ... ok
test url_bar::tests::navigation_target_matches_decision ... ok
test url_bar::tests::idn_is_punycoded ... ok
test url_bar::tests::script_and_data_urls_are_searched_not_opened ... ok
test url_bar::tests::search_urls_are_percent_encoded ... ok
test url_bar::tests::unknown_scheme_shaped_prefix_falls_back_to_search ... ok
test url_bar::tests::words_become_a_search ... ok
test url_bar::tests::whitespace_breaks_url_parsing ... ok

test result: ok. 82 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

[1m[92m   Doc-tests[0m argentum_core

running 3 tests
test crates\argentum-core\src\containers.rs - containers (line 12) ... ok
test crates\argentum-core\src\lib.rs - (line 21) ... ok
test crates\argentum-core\src\url_bar.rs - url_bar::resolve (line 128) ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.61s

```

## core clippy
```
[1m[92m    Checking[0m argentum-core v0.1.0 (D:\a\argentum\argentum\crates\argentum-core)
[1m[92m    Checking[0m argentum-cli v0.1.0 (D:\a\argentum\argentum\crates\argentum-cli)
[1m[91merror[0m[1m[97m: variable does not need to be mutable[0m
   [1m[96m--> [0mcrates\argentum-core\src\tabs.rs:714:21
    [1m[96m|[0m
[1m[96m714[0m [1m[96m|[0m             let mut store = crate::containers::ContainerStore::with_defaults();
    [1m[96m|[0m                 [1m[96m----[0m[1m[91m^^^^^[0m
    [1m[96m|[0m                 [1m[96m|[0m
    [1m[96m|[0m                 [1m[96mhelp: remove this `mut`[0m
    [1m[96m|[0m
    [1m[96m= [0m[1m[97mnote[0m: `-D unused-mut` implied by `-D warnings`
    [1m[96m= [0m[1m[97mhelp[0m: to override `-D warnings` add `#[allow(unused_mut)]`

[1m[91merror[0m: could not compile `argentum-core` (lib test) due to 1 previous error
```

## argentum-ui
```
[1m[92m   Compiling[0m argentum-ui v0.1.0 (D:\a\argentum\argentum\crates\argentum-ui)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 3.13s
```

## argentum (CEF shell, clippy)
```
[1m[92m   Compiling[0m aws-lc-sys v0.48.0
[1m[92m   Compiling[0m argentum-ui v0.1.0 (D:\a\argentum\argentum\crates\argentum-ui)
[1m[92m    Checking[0m argentum-core v0.1.0 (D:\a\argentum\argentum\crates\argentum-core)
[1m[92m   Compiling[0m aws-lc-rs v1.20.0
[1m[92m   Compiling[0m rustls v0.23.49
[1m[92m   Compiling[0m rustls-webpki v0.103.17
[1m[92m   Compiling[0m ureq v3.6.0
[1m[92m   Compiling[0m download-cef v3.0.1
[1m[92m   Compiling[0m cef-dll-sys v158.1.1+158.0.7
[1m[92m    Checking[0m cef v158.1.1+158.0.7
[1m[92m    Checking[0m argentum v0.1.0 (D:\a\argentum\argentum\crates\argentum)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 55.62s
```

## argentum (CEF shell, build + link)
```
[1m[92m   Compiling[0m aws-lc-sys v0.48.0
[1m[92m   Compiling[0m argentum-ui v0.1.0 (D:\a\argentum\argentum\crates\argentum-ui)
[1m[92m   Compiling[0m argentum-core v0.1.0 (D:\a\argentum\argentum\crates\argentum-core)
[1m[92m   Compiling[0m aws-lc-rs v1.20.0
[1m[92m   Compiling[0m rustls v0.23.49
[1m[92m   Compiling[0m rustls-webpki v0.103.17
[1m[92m   Compiling[0m ureq v3.6.0
[1m[92m   Compiling[0m download-cef v3.0.1
[1m[92m   Compiling[0m cef-dll-sys v158.1.1+158.0.7
[1m[92m   Compiling[0m cef v158.1.1+158.0.7
[1m[92m   Compiling[0m argentum v0.1.0 (D:\a\argentum\argentum\crates\argentum)
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 1m 01s
```

## rustfmt
```
```
