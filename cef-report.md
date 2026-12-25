# CEF build report

- commit: `bf9693bfe3615358a48ee431d953d1632d67a8d4`
- date: 2026-12-25T19:42:05Z
- core tests exit: **0**
- core clippy exit: **101**
- ui (clippy) exit: **0**
- shell (clippy) exit: **101**
- shell (build/link) exit: **101**
- rustfmt exit: **0**

## core
```
test chrome_import::tests::html_tracks_folder_nesting ... ok
test chrome_import::tests::html_without_bookmarks_is_empty_not_an_error ... ok
test chrome_import::tests::json_converts_dates ... ok
test chrome_import::tests::json_errors_are_reported ... ok
test chrome_import::tests::json_imports_the_bar_and_other_bookmarks ... ok
test chrome_import::tests::json_keeps_folders ... ok
test containers::tests::colour_hex_is_lowercase_rrggbb ... ok
test chrome_import::tests::json_skips_empty_urls_and_uses_the_url_as_title ... ok
test containers::tests::creating_a_container_with_an_existing_name_returns_the_existing_id ... ok
test containers::tests::default_session_is_unnamed_and_uncoloured ... ok
test containers::tests::defaults_ship_personal_and_work ... ok
test containers::tests::empty_store_has_only_the_default_session ... ok
test containers::tests::ids_are_never_reused_after_removal ... ok
test containers::tests::removed_containers_disappear_from_lookups ... ok
test containers::tests::storage_keys_are_unique_per_container ... ok
test history::tests::empty_urls_are_ignored ... ok
test history::tests::empty_queries_and_zero_limits_return_nothing ... ok
test history::tests::entries_can_be_removed_and_cleared ... ok
test history::tests::fresher_pages_rank_higher_at_equal_visits ... ok
test history::tests::host_matches_outrank_url_matches_outrank_title_matches ... ok
test history::tests::limit_is_respected ... ok
test history::tests::more_visits_rank_higher_at_equal_freshness ... ok
test history::tests::oldest_entries_are_evicted_first ... ok
test history::tests::recording_a_visit_stores_url_host_and_title ... ok
test history::tests::repeated_visits_merge_into_one_entry ... ok
test history::tests::search_is_case_insensitive_and_ignores_surrounding_space ... ok
test shortcuts::tests::ctrl_t_opens_a_tab_on_windows_and_linux ... ok
test history::tests::ties_are_broken_deterministically_by_url ... ok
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
test tabs::tests::closing_the_active_tab_focuses_the_right_neighbour ... ok
test tabs::tests::closing_the_last_tab_focuses_the_left_neighbour ... ok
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
test url_bar::tests::empty_input_does_nothing ... ok
test url_bar::tests::bare_domains_get_https ... ok
test url_bar::tests::engines_round_trip_through_their_names ... ok
test url_bar::tests::explicit_scheme_is_kept ... ok
test url_bar::tests::navigation_target_matches_decision ... ok
test url_bar::tests::localhost_and_ips_get_http ... ok
test url_bar::tests::question_mark_forces_a_search ... ok
test url_bar::tests::idn_is_punycoded ... ok
test url_bar::tests::script_and_data_urls_are_searched_not_opened ... ok
test url_bar::tests::search_urls_are_percent_encoded ... ok
test url_bar::tests::whitespace_breaks_url_parsing ... ok
test url_bar::tests::unknown_scheme_shaped_prefix_falls_back_to_search ... ok
test url_bar::tests::words_become_a_search ... ok

test result: ok. 82 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

[1m[92m   Doc-tests[0m argentum_core

running 3 tests
test crates\argentum-core\src\containers.rs - containers (line 12) ... ok
test crates\argentum-core\src\lib.rs - (line 21) ... ok
test crates\argentum-core\src\url_bar.rs - url_bar::resolve (line 128) ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s

```

## core clippy
```
[1m[92m    Checking[0m stable_deref_trait v1.2.1
[1m[92m    Checking[0m litemap v0.8.3
[1m[92m    Checking[0m utf_types v1.0.0
[1m[92m    Checking[0m zerofrom v0.1.8
[1m[92m    Checking[0m writeable v0.6.4
[1m[92m    Checking[0m yoke v0.8.4
[1m[92m    Checking[0m icu_properties_data v2.4.0
[1m[92m    Checking[0m utf8_iter v1.1.0
[1m[92m    Checking[0m icu_normalizer_data v2.4.0
[1m[92m    Checking[0m zerovec v0.11.9
[1m[92m    Checking[0m zerotrie v0.2.5
[1m[92m    Checking[0m smallvec v1.16.7
[1m[92m    Checking[0m percent-encoding v2.3.2
[1m[92m    Checking[0m form_urlencoded v1.2.3
[1m[92m    Checking[0m zmij v1.0.23
[1m[92m    Checking[0m serde_core v1.0.230
[1m[92m    Checking[0m itoa v1.0.19
[1m[92m    Checking[0m memchr v2.8.4
[1m[92m    Checking[0m tinystr v0.8.5
[1m[92m    Checking[0m potential_utf v0.1.6
[1m[92m    Checking[0m icu_collections v2.4.0
[1m[92m    Checking[0m icu_locale_core v2.4.0
[1m[92m    Checking[0m icu_provider v2.4.0
[1m[92m    Checking[0m icu_properties v2.4.0
[1m[92m    Checking[0m icu_normalizer v2.4.0
[1m[92m    Checking[0m serde_json v1.0.157
[1m[92m    Checking[0m idna_adapter v1.2.2
[1m[92m    Checking[0m idna v1.1.0
[1m[92m    Checking[0m url v2.5.9
[1m[92m    Checking[0m argentum-core v0.1.0 (D:\a\argentum\argentum\crates\argentum-core)
[1m[92m    Checking[0m argentum-cli v0.1.0 (D:\a\argentum\argentum\crates\argentum-cli)
[1m[91merror[0m[1m[97m: variable does not need to be mutable[0m
   [1m[96m--> [0mcrates\argentum-core\src\tabs.rs:699:21
    [1m[96m|[0m
[1m[96m699[0m [1m[96m|[0m             let mut store = crate::containers::ContainerStore::with_defaults();
    [1m[96m|[0m                 [1m[96m----[0m[1m[91m^^^^^[0m
    [1m[96m|[0m                 [1m[96m|[0m
    [1m[96m|[0m                 [1m[96mhelp: remove this `mut`[0m
    [1m[96m|[0m
    [1m[96m= [0m[1m[97mnote[0m: `-D unused-mut` implied by `-D warnings`
    [1m[96m= [0m[1m[97mhelp[0m: to override `-D warnings` add `#[allow(unused_mut)]`

[1m[91merror[0m[1m[97m: variable does not need to be mutable[0m
   [1m[96m--> [0mcrates\argentum-core\src\tabs.rs:715:21
    [1m[96m|[0m
[1m[96m715[0m [1m[96m|[0m             let mut store = crate::containers::ContainerStore::with_defaults();
    [1m[96m|[0m                 [1m[96m----[0m[1m[91m^^^^^[0m
    [1m[96m|[0m                 [1m[96m|[0m
    [1m[96m|[0m                 [1m[96mhelp: remove this `mut`[0m

[1m[91merror[0m: could not compile `argentum-core` (lib test) due to 2 previous errors
```

## argentum-ui
```
[1m[92m    Checking[0m potential_utf v0.1.6
[1m[92m   Compiling[0m windows-strings v0.5.1
[1m[92m   Compiling[0m windows-result v0.4.1
[1m[92m    Checking[0m icu_provider v2.4.0
[1m[92m   Compiling[0m hashbrown v0.17.2
[1m[92m   Compiling[0m heck v0.5.0
[1m[92m   Compiling[0m windows-core v0.62.2
[1m[92m    Checking[0m icu_collections v2.4.0
[1m[92m   Compiling[0m read-fonts v0.41.0
[1m[92m   Compiling[0m thiserror-impl v2.0.24
[1m[92m   Compiling[0m flate2 v1.1.11
[1m[92m   Compiling[0m slotmap v1.1.1
[1m[92m   Compiling[0m serde_core v1.0.230
[1m[92m   Compiling[0m float-cmp v0.9.0
[1m[92m   Compiling[0m strict-num v0.1.1
[1m[92m   Compiling[0m miniz_oxide v0.8.9
[1m[92m   Compiling[0m fdeflate v0.3.7
[1m[92m   Compiling[0m polycool v0.4.0
[1m[92m   Compiling[0m arrayref v0.3.9
[1m[92m   Compiling[0m khronos_api v3.1.0
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m tiny-skia-path v0.12.0
[1m[92m   Compiling[0m kurbo v0.13.2
[1m[92m   Compiling[0m png v0.18.1
[1m[92m   Compiling[0m euclid v0.22.14
[1m[92m   Compiling[0m windows-threading v0.2.1
[1m[92m   Compiling[0m utf_types v1.0.0
[1m[92m   Compiling[0m tinyvec v1.13.3
[1m[92m   Compiling[0m siphasher v1.0.6
[1m[92m   Compiling[0m byteorder-lite v0.1.0
[1m[92m   Compiling[0m zune-core v0.5.6
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m svgtypes v0.16.2
[1m[92m   Compiling[0m zune-jpeg v0.5.19
[1m[92m   Compiling[0m harfrust v0.12.0
[1m[92m   Compiling[0m skrifa v0.44.0
[1m[92m   Compiling[0m fontdb v0.24.0
[1m[92m   Compiling[0m utf8_iter v1.1.0
[1m[92m    Checking[0m icu_properties v2.4.0
[1m[92m   Compiling[0m windows-future v0.3.2
[1m[92m   Compiling[0m windows-numerics v0.3.1
[1m[92m   Compiling[0m windows-collections v0.3.2
[1m[92m   Compiling[0m strum_macros v0.28.0
[1m[92m   Compiling[0m roxmltree v0.21.3
[1m[92m   Compiling[0m simplecss v0.2.2
[1m[92m   Compiling[0m quick-error v2.0.1
[1m[92m   Compiling[0m color_quant v1.1.0
[1m[92m   Compiling[0m itoa v1.0.19
[1m[92m   Compiling[0m imagesize v0.15.0
[1m[92m   Compiling[0m unicode-script v0.5.9
[1m[92m   Compiling[0m xml-rs v0.8.29
[1m[92m   Compiling[0m base64 v0.23.1
[1m[92m   Compiling[0m unicode-bidi v0.3.18
[1m[92m   Compiling[0m weezl v0.1.12
[1m[92m   Compiling[0m unicode-vo v0.1.0
[1m[92m   Compiling[0m data-url v0.3.2
[1m[92m   Compiling[0m crossbeam-utils v0.8.23
[1m[92m   Compiling[0m xmlwriter v0.1.0
[1m[92m   Compiling[0m pico-args v0.5.0
[1m[92m   Compiling[0m gif v0.14.2
[1m[92m   Compiling[0m gl_generator v0.14.0
[1m[92m   Compiling[0m usvg v0.49.0
[1m[92m   Compiling[0m image-webp v0.2.5
[1m[92m    Checking[0m icu_normalizer v2.4.0
[1m[92m   Compiling[0m icu_locale_fallback v2.4.0
[1m[92m   Compiling[0m windows v0.62.2
[1m[92m   Compiling[0m tiny-skia v0.12.0
[1m[92m   Compiling[0m rgb v0.8.53
[1m[92m   Compiling[0m fixed_decimal v0.7.3
[1m[92m   Compiling[0m unicase v2.10.0
[1m[92m   Compiling[0m crossbeam-epoch v0.9.21
[1m[92m   Compiling[0m linebender_resource_handle v0.1.1
[1m[92m   Compiling[0m windows_x86_64_msvc v0.52.6
[1m[92m   Compiling[0m parlance v0.1.2
[1m[92m   Compiling[0m memmap2 v0.9.12
[1m[92m   Compiling[0m winnow v1.0.5
[1m[92m   Compiling[0m equivalent v1.0.3
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m fontique v0.12.0
[1m[92m   Compiling[0m toml_parser v1.1.7+spec-1.1.0
[1m[92m   Compiling[0m resvg v0.49.0
[1m[92m   Compiling[0m icu_decimal v2.4.0
[1m[92m   Compiling[0m derive_more v2.1.1
[1m[92m   Compiling[0m icu_normalizer_data v2.4.0
[1m[92m   Compiling[0m icu_properties_data v2.4.0
[1m[92m   Compiling[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m   Compiling[0m crossbeam-deque v0.8.8
[1m[92m   Compiling[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m   Compiling[0m htmlparser v0.2.1
[1m[92m   Compiling[0m icu_segmenter_data v2.4.0
[1m[92m   Compiling[0m toml_edit v0.25.22+spec-1.1.0
[1m[92m   Compiling[0m i-slint-common v1.19.1
[1m[92m   Compiling[0m rayon-core v1.13.0
[1m[92m   Compiling[0m rustversion v1.0.23
[1m[92m   Compiling[0m thiserror v2.0.24
[1m[92m    Checking[0m windows-targets v0.52.6
[1m[92m   Compiling[0m idna_adapter v1.2.2
[1m[92m   Compiling[0m proc-macro-crate v3.5.0
[1m[92m    Checking[0m lyon_geom v1.0.20
[1m[92m   Compiling[0m snafu-derive v0.8.9
[1m[92m   Compiling[0m read-fonts v0.47.0
[1m[92m   Compiling[0m either v1.19.0
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m percent-encoding v2.3.2
[1m[92m    Checking[0m raw-window-handle v0.6.2
[1m[92m   Compiling[0m unicode-width v0.2.3
[1m[92m   Compiling[0m rspolib v0.1.2
[1m[92m   Compiling[0m pxfm v0.2.4
[1m[92m   Compiling[0m moxcms v0.8.2
[1m[92m   Compiling[0m snafu v0.8.9
[1m[92m   Compiling[0m form_urlencoded v1.2.3
[1m[92m    Checking[0m field-offset v0.3.7
[1m[92m   Compiling[0m lyon_path v1.0.19
[1m[92m    Checking[0m icu_segmenter v2.4.0
[1m[92m   Compiling[0m num_enum_derive v0.7.6
[1m[92m   Compiling[0m idna v1.1.0
[1m[92m    Checking[0m windows-sys v0.52.0
[1m[92m   Compiling[0m glutin_egl_sys v0.7.1
[1m[92m   Compiling[0m glutin_wgl_sys v0.6.1
[1m[92m   Compiling[0m skrifa v0.50.0
[1m[92m    Checking[0m parley_data v0.12.0
[1m[92m   Compiling[0m const-field-offset-macro v0.2.1
[1m[92m   Compiling[0m serde_derive v1.0.230
[1m[92m   Compiling[0m rustc-hash v1.1.0
[1m[92m   Compiling[0m natord v1.0.9
[1m[92m   Compiling[0m hashbrown v0.14.5
[1m[92m    Checking[0m allocator-api2 v0.2.22
[1m[92m   Compiling[0m zeno v0.3.3
[1m[92m   Compiling[0m yazi v0.2.2
[1m[92m   Compiling[0m countme v3.0.1
[1m[92m   Compiling[0m anstyle v1.0.15
[1m[92m    Checking[0m parley_emoji v0.12.0
[1m[92m   Compiling[0m unicode-linebreak v0.1.5
[1m[92m   Compiling[0m lazy_static v1.5.1
[1m[92m   Compiling[0m text-size v1.1.1
[1m[92m   Compiling[0m i-slint-compiler v1.19.1
[1m[92m   Compiling[0m rowan v0.17.0
[1m[92m    Checking[0m parley_engine v0.12.0
[1m[92m   Compiling[0m annotate-snippets v0.12.18
[1m[92m   Compiling[0m swash v0.2.11
[1m[92m    Checking[0m hashbrown v0.16.1
[1m[92m    Checking[0m const-field-offset v0.2.1
[1m[92m   Compiling[0m num_enum v0.7.6
[1m[92m   Compiling[0m lyon_extra v1.1.0
[1m[92m   Compiling[0m image v0.25.10
[1m[92m   Compiling[0m url v2.5.9
[1m[92m   Compiling[0m rayon v1.12.0
[1m[92m   Compiling[0m itertools v0.15.0
[1m[92m   Compiling[0m strum v0.28.0
[1m[92m   Compiling[0m pin-project-internal v1.2.0
[1m[92m   Compiling[0m vtable-macro v0.5.1
[1m[92m   Compiling[0m glutin v0.32.3
[1m[92m   Compiling[0m winit v0.30.13
[1m[92m   Compiling[0m femtovg v0.28.0
[1m[92m   Compiling[0m typed-index-collections v3.5.0
[1m[92m   Compiling[0m pin-utils v0.1.1
[1m[92m    Checking[0m dpi v0.1.2
[1m[92m   Compiling[0m smol_str v0.3.7
[1m[92m   Compiling[0m by_address v1.2.1
[1m[92m    Checking[0m pin-project-lite v0.2.19
[1m[92m    Checking[0m tracing-core v0.1.37
[1m[92m    Checking[0m tracing v0.1.45
[1m[92m   Compiling[0m spin_on v0.1.1
[1m[92m    Checking[0m vtable v0.5.1
[1m[92m    Checking[0m pin-project v1.2.0
[1m[92m    Checking[0m clru v0.6.3
[1m[92m    Checking[0m parley v0.12.0
[1m[92m    Checking[0m lyon_algorithms v1.0.22
[1m[92m    Checking[0m taffy v0.15.1
[1m[92m   Compiling[0m i-slint-core-macros v1.19.1
[1m[92m    Checking[0m chrono v0.4.46
[1m[92m   Compiling[0m glutin-winit v0.5.0
[1m[92m    Checking[0m libloading v0.8.9
[1m[92m    Checking[0m windows-sys v0.61.2
[1m[92m    Checking[0m imgref v1.12.3
[1m[92m    Checking[0m pin-weak v1.1.0
[1m[92m    Checking[0m smol_str v0.2.2
[1m[92m   Compiling[0m muda v0.21.2
[1m[92m    Checking[0m error-code v3.4.0
[1m[92m    Checking[0m glow v0.18.0
[1m[92m    Checking[0m cursor-icon v1.2.0
[1m[92m    Checking[0m slab v0.4.12
[1m[92m    Checking[0m fnv v1.0.7
[1m[92m    Checking[0m scopeguard v1.2.0
[1m[92m    Checking[0m sys-locale v0.3.2
[1m[92m    Checking[0m i-slint-core v1.19.1
[1m[92m    Checking[0m clipboard-win v5.5.1
[1m[92m    Checking[0m crossbeam-channel v0.5.17
[1m[92m   Compiling[0m i-slint-backend-winit v1.19.1
[1m[92m    Checking[0m keyboard-types v0.8.3
[1m[92m    Checking[0m webbrowser v1.2.9
[1m[92m    Checking[0m i-slint-renderer-femtovg v1.19.1
[1m[92m    Checking[0m arboard v3.7.0
[1m[92m   Compiling[0m i-slint-backend-selector v1.19.1
[1m[92m    Checking[0m scoped-tls-hkt v0.1.5
[1m[92m   Compiling[0m slint-build v1.19.1
[1m[92m   Compiling[0m argentum-ui v0.1.0 (D:\a\argentum\argentum\crates\argentum-ui)
[1m[92m   Compiling[0m slint-macros v1.19.1
[1m[92m    Checking[0m slint v1.19.1
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 1m 31s
```

## argentum (CEF shell, clippy)
```
[1m[92m   Compiling[0m portable-atomic v1.15.0
[1m[92m   Compiling[0m zmij v1.0.23
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m anstyle v1.0.15
[1m[92m   Compiling[0m shlex v2.0.1
[1m[92m   Compiling[0m serde_json v1.0.157
[1m[92m   Compiling[0m jobserver v0.1.36
[1m[92m   Compiling[0m find-msvc-tools v0.1.18
[1m[92m   Compiling[0m serde v1.0.230
[1m[92m   Compiling[0m cc v1.16.0
[1m[92m   Compiling[0m once_cell v1.21.4
[1m[92m   Compiling[0m read-fonts v0.41.0
[1m[92m   Compiling[0m percent-encoding v2.3.2
[1m[92m   Compiling[0m dunce v1.0.5
[1m[92m   Compiling[0m thiserror v2.0.24
[1m[92m   Compiling[0m windows-link v0.101.0
[1m[92m   Compiling[0m zeroize v1.9.2
[1m[92m   Compiling[0m aws-lc-rs v1.20.0
[1m[92m   Compiling[0m cmake v0.1.58
[1m[92m   Compiling[0m windows-sys v0.101.0
[1m[92m   Compiling[0m rustls-pki-types v1.16.0
[1m[92m   Compiling[0m read-fonts v0.47.0
[1m[92m   Compiling[0m libc v0.2.192
[1m[92m   Compiling[0m aws-lc-sys v0.48.0
[1m[92m   Compiling[0m utf8parse v0.2.2
[1m[92m   Compiling[0m httparse v1.10.1
[1m[92m   Compiling[0m once_cell_polyfill v1.70.2
[1m[92m   Compiling[0m anstyle-wincon v3.0.12
[1m[92m   Compiling[0m anstyle-parse v1.0.1
[1m[92m   Compiling[0m anstyle-query v1.1.6
[1m[92m   Compiling[0m form_urlencoded v1.2.3
[1m[92m   Compiling[0m filetime v0.2.30
[1m[92m   Compiling[0m rustls v0.23.49
[1m[92m   Compiling[0m colorchoice v1.0.6
[1m[92m   Compiling[0m untrusted v0.9.0
[1m[92m   Compiling[0m bytes v1.12.2
[1m[92m   Compiling[0m is_terminal_polyfill v1.70.2
[1m[92m   Compiling[0m anstream v1.0.1
[1m[92m   Compiling[0m http v1.6.0
[1m[92m   Compiling[0m url v2.5.9
[1m[92m   Compiling[0m harfrust v0.12.0
[1m[92m   Compiling[0m skrifa v0.44.0
[1m[92m   Compiling[0m fontique v0.12.0
[1m[92m   Compiling[0m usvg v0.49.0
[1m[92m   Compiling[0m skrifa v0.50.0
[1m[92m   Compiling[0m resvg v0.49.0
[1m[92m   Compiling[0m i-slint-common v1.19.1
[1m[92m   Compiling[0m swash v0.2.11
[1m[92m   Compiling[0m lyon_extra v1.1.0
[1m[92m   Compiling[0m annotate-snippets v0.12.18
[1m[92m    Checking[0m windows-sys v0.61.2
[1m[92m   Compiling[0m aho-corasick v1.1.5
[1m[92m   Compiling[0m fs-err v3.3.3
[1m[92m   Compiling[0m strsim v0.11.1
[1m[92m   Compiling[0m subtle v2.6.1
[1m[92m   Compiling[0m regex-syntax v0.8.12
[1m[92m   Compiling[0m clap_lex v1.1.2
[1m[92m   Compiling[0m encode_unicode v1.0.0
[1m[92m   Compiling[0m console v0.16.8
[1m[92m   Compiling[0m i-slint-compiler v1.19.1
[1m[92m   Compiling[0m regex-automata v0.4.19
[1m[92m   Compiling[0m clap_builder v4.6.10
[1m[92m   Compiling[0m ureq-proto v0.7.2
[1m[92m   Compiling[0m webpki-roots v1.0.12
[1m[92m   Compiling[0m i-slint-core-macros v1.19.1
[1m[92m   Compiling[0m clap_derive v4.6.9
[1m[92m   Compiling[0m unit-prefix v0.5.2
[1m[92m   Compiling[0m libbz2-rs-sys v0.2.8
[1m[92m   Compiling[0m anyhow v1.0.105
[1m[92m   Compiling[0m utf8-zero v0.8.1
[1m[92m    Checking[0m i-slint-core v1.19.1
[1m[92m   Compiling[0m clap v4.6.10
[1m[92m   Compiling[0m bzip2 v0.6.1
[1m[92m   Compiling[0m indicatif v0.18.6
[1m[92m   Compiling[0m tar v0.4.47
[1m[92m   Compiling[0m regex v1.13.2
[1m[92m   Compiling[0m semver v1.0.28
[1m[92m   Compiling[0m sha1_smol v1.0.1
[1m[92m    Checking[0m muda v0.21.2
[1m[92m    Checking[0m arboard v3.7.0
[1m[92m    Checking[0m webbrowser v1.2.9
[1m[92m   Compiling[0m i-slint-backend-selector v1.19.1
[1m[92m    Checking[0m i-slint-renderer-femtovg v1.19.1
[1m[92m    Checking[0m i-slint-backend-winit v1.19.1
[1m[92m    Checking[0m argentum-core v0.1.0 (D:\a\argentum\argentum\crates\argentum-core)
[1m[92m   Compiling[0m slint-build v1.19.1
[1m[92m   Compiling[0m argentum-ui v0.1.0 (D:\a\argentum\argentum\crates\argentum-ui)
[1m[92m   Compiling[0m slint-macros v1.19.1
[1m[92m   Compiling[0m rustls-webpki v0.103.17
[1m[92m    Checking[0m slint v1.19.1
[1m[92m   Compiling[0m ureq v3.6.0
[1m[92m   Compiling[0m download-cef v3.0.1
[1m[92m   Compiling[0m cef-dll-sys v158.1.1+158.0.7
[1m[92m    Checking[0m cef v158.1.1+158.0.7
[1m[92m    Checking[0m argentum v0.1.0 (D:\a\argentum\argentum\crates\argentum)
[1m[91merror[E0599][0m[1m[97m: no associated function or constant named `TRANSPARENT` found for struct `slint::Color` in the current scope[0m
   [1m[96m--> [0mcrates\argentum\src\shell.rs:310:39
    [1m[96m|[0m
[1m[96m310[0m [1m[96m|[0m                 accent: slint::Color::TRANSPARENT,
    [1m[96m|[0m                                       [1m[91m^^^^^^^^^^^[0m [1m[91massociated function or constant not found in `slint::Color`[0m

[1m[91merror[E0599][0m[1m[97m: no associated function or constant named `TRANSPARENT` found for struct `slint::Color` in the current scope[0m
   [1m[96m--> [0mcrates\argentum\src\shell.rs:728:55
    [1m[96m|[0m
[1m[96m728[0m [1m[96m|[0m                         None => (false, slint::Color::TRANSPARENT),
    [1m[96m|[0m                                                       [1m[91m^^^^^^^^^^^[0m [1m[91massociated function or constant not found in `slint::Color`[0m

[1m[97mFor more information about this error, try `rustc --explain E0599`.[0m
[1m[91merror[0m: could not compile `argentum` (bin "argentum" test) due to 2 previous errors
[1m[93mwarning[0m: build failed, waiting for other jobs to finish...
[1m[91merror[0m: could not compile `argentum` (bin "argentum") due to 2 previous errors
```

## argentum (CEF shell, build + link)
```
[1m[92m   Compiling[0m derive_more-impl v2.1.1
[1m[92m   Compiling[0m image-webp v0.2.5
[1m[92m   Compiling[0m getrandom v0.4.4
[1m[92m   Compiling[0m arrayvec v0.7.9
[1m[92m   Compiling[0m jobserver v0.1.36
[1m[92m   Compiling[0m icu_decimal_data v2.4.0
[1m[92m   Compiling[0m read-fonts v0.41.0
[1m[92m   Compiling[0m fixed_decimal v0.7.3
[1m[92m   Compiling[0m unicase v2.10.0
[1m[92m   Compiling[0m cc v1.16.0
[1m[92m   Compiling[0m pulldown-cmark v0.13.6
[1m[92m   Compiling[0m icu_decimal v2.4.0
[1m[92m   Compiling[0m memoffset v0.9.1
[1m[92m   Compiling[0m polycool v0.4.0
[1m[92m   Compiling[0m htmlparser v0.2.1
[1m[92m   Compiling[0m kurbo v0.13.2
[1m[92m   Compiling[0m cmake v0.1.58
[1m[92m   Compiling[0m icu_properties v2.4.0
[1m[92m   Compiling[0m aws-lc-sys v0.48.0
[1m[92m   Compiling[0m svgtypes v0.16.2
[1m[92m   Compiling[0m harfrust v0.12.0
[1m[92m   Compiling[0m skrifa v0.44.0
[1m[92m   Compiling[0m fontdb v0.24.0
[1m[92m   Compiling[0m either v1.19.0
[1m[92m   Compiling[0m pxfm v0.2.4
[1m[92m   Compiling[0m yazi v0.2.2
[1m[92m   Compiling[0m zeno v0.3.3
[1m[92m   Compiling[0m gl_generator v0.14.0
[1m[92m   Compiling[0m usvg v0.49.0
[1m[92m   Compiling[0m moxcms v0.8.2
[1m[92m   Compiling[0m slotmap v1.1.1
[1m[92m   Compiling[0m tiny-skia v0.12.0
[1m[92m   Compiling[0m windows v0.62.2
[1m[92m   Compiling[0m unicode-linebreak v0.1.5
[1m[92m   Compiling[0m resvg v0.49.0
[1m[92m   Compiling[0m fontique v0.12.0
[1m[92m   Compiling[0m image v0.25.10
[1m[92m   Compiling[0m itertools v0.15.0
[1m[92m   Compiling[0m derive_more v2.1.1
[1m[92m   Compiling[0m indexmap v2.15.0
[1m[92m   Compiling[0m i-slint-common v1.19.1
[1m[92m   Compiling[0m toml_edit v0.25.22+spec-1.1.0
[1m[92m   Compiling[0m windows_x86_64_msvc v0.52.6
[1m[92m   Compiling[0m parlance v0.1.2
[1m[92m   Compiling[0m proc-macro-crate v3.5.0
[1m[92m   Compiling[0m idna_adapter v1.2.2
[1m[92m   Compiling[0m windows-targets v0.52.6
[1m[92m   Compiling[0m icu_segmenter_data v2.4.0
[1m[92m   Compiling[0m lyon_geom v1.0.20
[1m[92m   Compiling[0m read-fonts v0.47.0
[1m[92m   Compiling[0m raw-window-handle v0.6.2
[1m[92m   Compiling[0m lyon_path v1.0.19
[1m[92m   Compiling[0m icu_segmenter v2.4.0
[1m[92m   Compiling[0m windows-sys v0.52.0
[1m[92m   Compiling[0m idna v1.1.0
[1m[92m   Compiling[0m skrifa v0.50.0
[1m[92m   Compiling[0m num_enum_derive v0.7.6
[1m[92m   Compiling[0m glutin_wgl_sys v0.6.1
[1m[92m   Compiling[0m glutin_egl_sys v0.7.1
[1m[92m   Compiling[0m parley_data v0.12.0
[1m[92m   Compiling[0m form_urlencoded v1.2.3
[1m[92m   Compiling[0m field-offset v0.3.7
[1m[92m   Compiling[0m parley_emoji v0.12.0
[1m[92m   Compiling[0m allocator-api2 v0.2.22
[1m[92m   Compiling[0m http v1.6.0
[1m[92m   Compiling[0m rowan v0.17.0
[1m[92m   Compiling[0m hashbrown v0.16.1
[1m[92m   Compiling[0m rspolib v0.1.2
[1m[92m   Compiling[0m parley_engine v0.12.0
[1m[92m   Compiling[0m const-field-offset v0.2.1
[1m[92m   Compiling[0m url v2.5.9
[1m[92m   Compiling[0m num_enum v0.7.6
[1m[92m   Compiling[0m swash v0.2.11
[1m[92m   Compiling[0m rayon v1.12.0
[1m[92m   Compiling[0m lyon_extra v1.1.0
[1m[92m   Compiling[0m aho-corasick v1.1.5
[1m[92m   Compiling[0m windows-sys v0.61.2
[1m[92m   Compiling[0m pin-project-lite v0.2.19
[1m[92m   Compiling[0m dpi v0.1.2
[1m[92m   Compiling[0m tracing-core v0.1.37
[1m[92m   Compiling[0m tracing v0.1.45
[1m[92m   Compiling[0m i-slint-compiler v1.19.1
[1m[92m   Compiling[0m regex-automata v0.4.19
[1m[92m   Compiling[0m pin-project v1.2.0
[1m[92m   Compiling[0m vtable v0.5.1
[1m[92m   Compiling[0m ureq-proto v0.7.2
[1m[92m   Compiling[0m crossbeam-utils v0.8.23
[1m[92m   Compiling[0m parley v0.12.0
[1m[92m   Compiling[0m clru v0.6.3
[1m[92m   Compiling[0m filetime v0.2.30
[1m[92m   Compiling[0m lyon_algorithms v1.0.22
[1m[92m   Compiling[0m taffy v0.15.1
[1m[92m   Compiling[0m strum v0.28.0
[1m[92m   Compiling[0m i-slint-core-macros v1.19.1
[1m[92m   Compiling[0m chrono v0.4.46
[1m[92m   Compiling[0m libloading v0.8.9
[1m[92m   Compiling[0m error-code v3.4.0
[1m[92m   Compiling[0m cursor-icon v1.2.0
[1m[92m   Compiling[0m scopeguard v1.2.0
[1m[92m   Compiling[0m imgref v1.12.3
[1m[92m   Compiling[0m pin-weak v1.1.0
[1m[92m   Compiling[0m sys-locale v0.3.2
[1m[92m   Compiling[0m glow v0.18.0
[1m[92m   Compiling[0m smol_str v0.2.2
[1m[92m   Compiling[0m slab v0.4.12
[1m[92m   Compiling[0m fnv v1.0.7
[1m[92m   Compiling[0m i-slint-core v1.19.1
[1m[92m   Compiling[0m femtovg v0.28.0
[1m[92m   Compiling[0m winit v0.30.13
[1m[92m   Compiling[0m clipboard-win v5.5.1
[1m[92m   Compiling[0m glutin v0.32.3
[1m[92m   Compiling[0m tar v0.4.47
[1m[92m   Compiling[0m crossbeam-channel v0.5.17
[1m[92m   Compiling[0m regex v1.13.2
[1m[92m   Compiling[0m keyboard-types v0.8.3
[1m[92m   Compiling[0m muda v0.21.2
[1m[92m   Compiling[0m aws-lc-rs v1.20.0
[1m[92m   Compiling[0m rustls v0.23.49
[1m[92m   Compiling[0m glutin-winit v0.5.0
[1m[92m   Compiling[0m arboard v3.7.0
[1m[92m   Compiling[0m i-slint-renderer-femtovg v1.19.1
[1m[92m   Compiling[0m webbrowser v1.2.9
[1m[92m   Compiling[0m i-slint-backend-selector v1.19.1
[1m[92m   Compiling[0m rustls-webpki v0.103.17
[1m[92m   Compiling[0m scoped-tls-hkt v0.1.5
[1m[92m   Compiling[0m i-slint-backend-winit v1.19.1
[1m[92m   Compiling[0m slint-build v1.19.1
[1m[92m   Compiling[0m argentum-ui v0.1.0 (D:\a\argentum\argentum\crates\argentum-ui)
[1m[92m   Compiling[0m slint-macros v1.19.1
[1m[92m   Compiling[0m slint v1.19.1
[1m[92m   Compiling[0m ureq v3.6.0
[1m[92m   Compiling[0m download-cef v3.0.1
[1m[92m   Compiling[0m argentum-core v0.1.0 (D:\a\argentum\argentum\crates\argentum-core)
[1m[92m   Compiling[0m cef-dll-sys v158.1.1+158.0.7
[1m[92m   Compiling[0m cef v158.1.1+158.0.7
[1m[92m   Compiling[0m argentum v0.1.0 (D:\a\argentum\argentum\crates\argentum)
[1m[91merror[E0599][0m[1m[97m: no associated function or constant named `TRANSPARENT` found for struct `slint::Color` in the current scope[0m
   [1m[96m--> [0mcrates\argentum\src\shell.rs:310:39
    [1m[96m|[0m
[1m[96m310[0m [1m[96m|[0m                 accent: slint::Color::TRANSPARENT,
    [1m[96m|[0m                                       [1m[91m^^^^^^^^^^^[0m [1m[91massociated function or constant not found in `slint::Color`[0m

[1m[91merror[E0599][0m[1m[97m: no associated function or constant named `TRANSPARENT` found for struct `slint::Color` in the current scope[0m
   [1m[96m--> [0mcrates\argentum\src\shell.rs:728:55
    [1m[96m|[0m
[1m[96m728[0m [1m[96m|[0m                         None => (false, slint::Color::TRANSPARENT),
    [1m[96m|[0m                                                       [1m[91m^^^^^^^^^^^[0m [1m[91massociated function or constant not found in `slint::Color`[0m

[1m[97mFor more information about this error, try `rustc --explain E0599`.[0m
[1m[91merror[0m: could not compile `argentum` (bin "argentum") due to 2 previous errors
```

## rustfmt
```
```
