//! English interactive chat messages. Loop entry, prompts, and turn-end notices only.

/// Interactive loop start notice. Shows the hint text.
pub const CHAT_STARTED: &str = "Interactive chat started. Type a message and press Enter. Type /exit or press an empty line to quit";

/// Input prompt shown before each read.
pub const CHAT_INPUT_PROMPT: &str = "> ";

/// Empty input ends the conversation notice.
pub const CHAT_ENDED: &str = "Conversation ended";

/// Loop failure notice. Appends the failure reason.
pub const CHAT_TURN_FAILED: &str = "The turn failed: {}";

/// Turn metrics line. Appends the metrics summary text.
pub const CHAT_TURN_METRICS: &str = "turn: {}";

/// One recorded turn metric line. Appends model name, token count, and outcome text.
pub const CHAT_TURN_METRIC_LINE: &str = "{} — {} tokens — {}";

/// Turn outcome text: ended with a final answer.
pub const CHAT_OUTCOME_ANSWERED: &str = "answered";

/// Turn outcome text: round limit reached.
pub const CHAT_OUTCOME_TURN_LIMIT: &str = "round limit reached";

/// Turn outcome text: transport error.
pub const CHAT_OUTCOME_FAILED: &str = "transport error";

/// Turn outcome text: tool unsupported.
pub const CHAT_OUTCOME_UNSUPPORTED: &str = "tool unsupported";

/// Turn outcome text: cancelled by the user.
pub const CHAT_OUTCOME_CANCELLED: &str = "cancelled by the user";
