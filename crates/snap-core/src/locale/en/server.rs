//! English server messages. Auth decisions, credential read failures, and session route signal conversion only.

/// Message when the bind address is not loopback or external IP format. No value appended.
pub const AUTH_POLICY_NOT_LOOPBACK: &str =
    "Cannot parse the server bind address as a loopback or external IP";

/// Message when binding externally while the toggle is off.
pub const AUTH_POLICY_TOKEN_REQUIRED: &str =
    "External binding requires allow_external to be enabled along with token auth";

/// Message when no token exists.
pub const AUTH_TOKEN_MISSING: &str =
    "No server token; set it in the credentials file or the environment variable";

/// Message when the token is empty.
pub const AUTH_TOKEN_EMPTY: &str = "The server token is empty";

/// Message when the environment and file tokens differ. No value appended.
pub const AUTH_TOKEN_MISMATCH: &str =
    "The environment token and the credentials file token do not match";

/// Message when token check rejects. Does not reveal match details.
pub const AUTH_REJECTED: &str = "Request rejected because the token does not match";

/// Message when the Authorization header is absent.
pub const AUTH_HEADER_MISSING: &str = "The Authorization header is missing";

/// Message when the Bearer scheme prefix is absent. No value appended.
pub const AUTH_HEADER_SCHEME: &str = "The token must use the Bearer scheme";

/// Message when the credentials file shape fails. Path appended.
pub const AUTH_TOKEN_SHAPE_FAILED: &str = "Invalid server_token format in credentials file";

/// Message when the session route request body cannot be parsed.
pub const SESSION_BODY_FAILED: &str = "The request body could not be parsed";

/// Message when the session route request body has no project folder path.
pub const SESSION_PROJECT_MISSING: &str = "The request body has no project folder path";

/// Message when the session rename body has an empty name (decision 106).
pub const SESSION_NAME_MISSING: &str = "The request body has no name";

/// Message when the turn route prompt is empty.
pub const TURN_PROMPT_MISSING: &str = "The request body has no prompt text";

/// Message when the model could not be prepared for a turn.
pub const TURN_PREPARE_FAILED: &str = "The model needed for the turn could not be prepared";

/// Message when the turn result could not be stored.
pub const TURN_STORE_FAILED: &str = "The turn result could not be stored";

/// Message when the approval decision request body cannot be parsed.
pub const APPROVAL_BODY_FAILED: &str = "The decision request body could not be parsed";

/// Message when the queued message request body cannot be parsed.
pub const QUEUE_BODY_FAILED: &str = "The message request body could not be parsed";

/// Message when the queued message text is empty.
pub const QUEUE_MESSAGE_MISSING: &str = "The request body has no message text";

/// Message when the message queue is full. No depth number appended.
pub const QUEUE_FULL: &str = "The message queue is full, so the new message was not accepted";

/// Prefix for inline comment queue injection. Prepended when a comment is injected into the session message queue as a system message.
pub const DIFF_COMMENT_QUEUE_PREFIX: &str = "[inline comment]";

/// Message when the decision value is not allow or deny.
pub const APPROVAL_DECISION_INVALID: &str = "The decision must be either allow or deny";

/// Message when the bind address cannot be parsed as an IP.
pub const BIND_ADDRESS_FAILED: &str = "Cannot parse the server bind address as an IP address";

/// Message when binding externally while the toggle is off.
pub const BIND_EXTERNAL_DISABLED: &str = "External binding requires allow_external to be enabled";

/// Message when binding externally without a token.
pub const BIND_TOKEN_REQUIRED: &str = "External binding cannot start without a token";

/// Message when TLS material cannot be prepared.
pub const BIND_TLS_FAILED: &str = "Failed to prepare TLS material";

/// Message when the listen socket cannot be opened.
pub const BIND_LISTEN_FAILED: &str = "Failed to open the listen socket";

/// Message when the async runtime cannot be built.
pub const BIND_RUNTIME_FAILED: &str = "Failed to build the async runtime";

/// Message when the token cannot be read from the credential store.
pub const TOKEN_CREDENTIAL_FAILED: &str = "Failed to read the token from the credential store";

/// Message when randomness for token rotation cannot be produced.
pub const TOKEN_RANDOM_FAILED: &str = "Failed to produce randomness for token rotation";

/// Message when the cache folder cannot be created.
pub const TLS_FOLDER_FAILED: &str = "Failed to create the TLS cache folder";

/// Message when the cache files cannot be read or parsed.
pub const TLS_CACHE_UNREADABLE: &str = "Failed to read the TLS cache files";

/// Message when the key or certificate cannot be written.
pub const TLS_CACHE_WRITE_FAILED: &str = "Failed to write the TLS cache files";

/// Message when a new certificate cannot be issued.
pub const TLS_ISSUE_FAILED: &str = "Failed to issue the certificate";

/// Prefix for the turn attachment notice. Prefixed once before the reason texts.
pub const ATTACHMENT_MARK: &str = "[attachment]";

/// Message when an attachment could not be decoded from base64.
pub const ATTACHMENT_BASE64_FAILED: &str = "attachment removed: base64 decoding failed";

/// Message when an attachment is not png, jpeg, gif, or webp.
pub const ATTACHMENT_UNSUPPORTED_TYPE: &str = "attachment removed: not a png/jpeg/gif/webp image";

/// Message when an image exceeded the size limit. No size number appended.
pub const ATTACHMENT_OVER_LIMIT: &str = "attachment removed: image size over the limit";

/// Message when the side chat message text is empty.
pub const SIDE_MESSAGE_MISSING: &str = "The request body has no side chat message text";

/// Message when the model could not be prepared for a side chat.
pub const SIDE_PREPARE_FAILED: &str = "The model needed for the side chat could not be prepared";

/// Message when the side chat result could not be stored.
pub const SIDE_STORE_FAILED: &str = "The side chat result could not be stored";
