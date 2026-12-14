//! English instruction-file index phrases. Row prefix and over-limit notices live here.
//! Values carry `{}` slots filled with numbers (this file is the wording source).

/// Index row prefix. The `{}` slot takes the file path.
pub const INDEX_ROW_MARK: &str = "Instruction file: {}";

/// Index over-limit notice. The `{}` slot takes the row count past the limit.
pub const INDEX_OVER_LIMIT: &str = "Instruction index is over the limit. Rows past the limit: {}";
