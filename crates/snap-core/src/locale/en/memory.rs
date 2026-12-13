//! English memory layer phrases. Standing layer, age marks, and index limit phrases live here.
//! Values carry `{}` slots filled with numbers (this file is the wording source, assembly is in logic).

/// Index over-limit notice. The `{}` slot takes the byte count past the limit.
pub const MEMORY_OVER_LIMIT: &str = "Memory index is over the limit. Bytes past the limit: {}";

/// Prefix marking a standing constraint line in the standing layer.
pub const MEMORY_STANDING_MARK: &str = "Standing constraint";

/// Standing layer age mark. The first `{}` takes the mark, the second takes elapsed seconds.
pub const MEMORY_STANDING_AGE: &str = "{0} {1}s elapsed";

/// Index line age suffix. The `{}` slot takes elapsed seconds.
pub const MEMORY_LINE_AGE: &str = "{}s ago";
