//! English model switch phrases. Window recheck, pre-compaction, and state notice phrases.

/// Pre-compaction notice after a model switch. Appends the new window size and result.
pub const SWITCH_PRECOMPACT: &str =
    "The new model window is smaller, so compaction ran before the next request";

/// Notice that no compaction was needed after a model switch. Window grew or stayed.
pub const SWITCH_WINDOW_FITS: &str = "The new model window is larger, so no compaction ran";

/// Notice that pre-compaction failed after a model switch. The reason comes from the compaction result.
pub const SWITCH_PRECOMPACT_FAILED: &str =
    "Pre-compaction failed. It will be retried on the next request";

/// Notice that the temporary state file was refreshed after a model switch. Appends the path.
pub const SWITCH_STATE_SAVED: &str = "The temporary state file was refreshed";
