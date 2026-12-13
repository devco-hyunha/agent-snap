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

/// Message when the approval decision request body cannot be parsed.
pub const APPROVAL_BODY_FAILED: &str = "The decision request body could not be parsed";

/// Message when the decision value is not allow or deny.
pub const APPROVAL_DECISION_INVALID: &str = "The decision must be either allow or deny";
