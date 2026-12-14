//! English compaction phrases. Notice and refusal phrases for the two-stage compaction live here.

/// Stage 1 (tool output pruning) success notice. Appends the count of pruned tool results.
pub const COMPACT_PRUNED: &str = "Old tool outputs were pruned";

/// Stage 2 (summarization) success notice. Appends the count of kept instructions and constraints.
pub const COMPACT_SUMMARIZED: &str = "Older turns were replaced with a summary. Current instructions, approvals, constraints, and unfinished work are kept";

/// Notice that the instruction file was re-injected after compaction.
pub const COMPACT_RULES_REINJECTED: &str = "The instruction file was re-injected";

/// Refusal when the context still exceeds the window after compaction. Appends the stage 1 fallback result.
pub const COMPACT_REFUSED: &str =
    "The context still exceeds the window after compaction. Only tool output pruning was applied";

/// Backoff notice when the summarization attempt limit is exceeded. Appends the wait condition.
pub const COMPACT_BACKOFF: &str =
    "Summarization reached the attempt limit. Retrying after the conversation grows further";

/// Summary response does not match the structured template.
pub const COMPACT_TEMPLATE_MISSING: &str =
    "The summary response does not match the structured template";

/// Summary response is empty.
pub const COMPACT_SUMMARY_EMPTY: &str = "The summary response is empty";

/// Nothing to compact.
pub const COMPACT_NOTHING_TO_DO: &str = "There is no conversation to compact";

/// Constraint candidate markers. A user line that contains any of these is treated as an instruction, approval, or prohibition candidate.
/// Markers differ per language; the logic only checks whether a line contains an entry from this list (the locale is the source of truth for the wording).
pub const COMPACT_CONSTRAINT_MARKERS: [&str; 9] = [
    "do not", "don't", "never", "forbid", "prohibit", "exclude", "except", "allow", "only",
];
