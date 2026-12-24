//! User-facing dock text, in English only.
//! `&` marks the menu access key.

use muelle_config::Language;

mod en;

pub struct Strings {
    pub open: &'static str,
    pub new_window: &'static str,
    pub keep_in_dock: &'static str,
    pub show_in_explorer: &'static str,
    pub quit_app: &'static str,
    pub end_task: &'static str,
    pub end_task_failed: &'static str,
    pub empty_bin: &'static str,
    pub turn_hiding_on: &'static str,
    pub turn_hiding_off: &'static str,
    pub quit_dock: &'static str,
    pub start: &'static str,
    pub remove: &'static str,
    pub close_window: &'static str,
    pub ungroup: &'static str,
    /// Adds a separator after a pinned app or group (issue #152).
    pub add_separator: &'static str,
    pub settings: &'static str,
    pub run_as_admin: &'static str,
    pub task_manager: &'static str,
    pub windows_settings: &'static str,
    pub usage_title: &'static str,
    pub usage_refresh: &'static str,
    pub claude_permission: &'static str,
    pub claude_question: &'static str,
    pub claude_done: &'static str,
    pub notice_open: &'static str,
    pub usage_refreshing: &'static str,
    pub usage_sign_in: &'static str,
    pub usage_claude_sign_in: &'static str,
    pub usage_gemini_sign_in: &'static str,
    pub usage_unavailable: &'static str,
    pub usage_loading: &'static str,
    pub usage_stale: &'static str,
    pub usage_resets: &'static str,
    pub usage_updated: &'static str,
    pub usage_used: &'static str,
    pub media_title: &'static str,
    pub media_no_output: &'static str,
    pub media_no_progress: &'static str,
    pub media_search: &'static str,
    pub media_scanning: &'static str,
    pub media_empty: &'static str,
    pub media_no_matches: &'static str,
    pub folder_empty: &'static str,
    pub folder_unavailable: &'static str,
    pub change_folder: &'static str,
    pub remove_from_dock: &'static str,
    pub shell_operation_failed: &'static str,
    pub keyboard_settings: &'static str,
    /// The island's context menu: hide the part right-clicked, or open its page.
    pub island_hide_player: &'static str,
    pub island_hide_usage: &'static str,
    pub island_settings: &'static str,
    /// The shelf's popup title.
    pub shelf_title: &'static str,
    /// Shown while a file is dragged over the bar.
    pub shelf_drop: &'static str,
    /// The shelf's limits, under the drop hint.
    pub shelf_limit: &'static str,
    /// Empties the shelf.
    pub shelf_clear: &'static str,
    /// Under a file still being copied.
    pub shelf_copying: &'static str,
    /// A dropped file was over the size limit.
    pub shelf_too_large: &'static str,
    /// The shelf had no room for a dropped file.
    pub shelf_full: &'static str,
    /// A dropped folder was left out.
    pub shelf_folder: &'static str,
    /// A dropped file could not be copied.
    pub shelf_failed: &'static str,
    /// A Dock item's tile (#195): the item that opens the colors, then the
    /// colors' menu.
    pub icon_color: &'static str,
    pub icon_color_auto: &'static str,
    pub icon_color_more: &'static str,
    pub icon_color_none: &'static str,
    /// The names of `tiles::PALETTE`, in its order.
    pub tile_colors: [&'static str; 10],
    /// The menu bar's speaker menu: its two lists and Windows' sound page.
    pub sound_output: &'static str,
    pub sound_input: &'static str,
    pub sound_settings: &'static str,
    /// The battery's menu: Windows' power modes, in `PowerMode::ALL` order.
    pub power_mode: &'static str,
    pub power_modes: [&'static str; 3],
    pub battery_settings: &'static str,
    pub keyboard: &'static str,
    pub jump_pinned: &'static str,
    pub jump_frequent: &'static str,
    pub jump_recent: &'static str,
    pub jump_tasks: &'static str,
    pub system_about: &'static str,
    pub system_windows_settings: &'static str,
    pub system_muelle_settings: &'static str,
    pub system_force_quit_app: &'static str,
    pub system_force_quit: &'static str,
    pub system_no_apps: &'static str,
    pub system_sleep: &'static str,
    pub system_restart: &'static str,
    pub system_shut_down: &'static str,
    pub system_ask_restart: &'static str,
    pub system_ask_shut_down: &'static str,
    pub system_ask_force_quit: &'static str,
    /// The Dock clock's menu (issue #159).
    pub date_time_settings: &'static str,
    pub hide_clock: &'static str,
    /// Pinned dock folder stacks (issue #176).
    pub add_folder_to_dock: &'static str,
    pub open_in_explorer: &'static str,
    pub folder_sort_by: &'static str,
    pub folder_sort_name: &'static str,
    pub folder_sort_date_added: &'static str,
    pub folder_sort_date_modified: &'static str,
    pub folder_sort_kind: &'static str,
    pub folder_view_as: &'static str,
    pub folder_view_grid: &'static str,
    pub folder_view_fan: &'static str,
    pub folder_view_list: &'static str,
}

pub fn set_language(_language: Language) {
    // English only: every choice resolves to the English catalog.
}

pub fn text() -> &'static Strings {
    &en::TEXT
}

/// The language the text is in, never `Auto`. Part of the menu bar's
/// rendered-content key.
pub fn language() -> Language {
    Language::En
}
