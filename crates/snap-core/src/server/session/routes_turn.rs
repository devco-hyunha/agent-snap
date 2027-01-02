//! 세션 동기 턴 실행 라우트.

use crate::server::session::body::turn_body;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::routes::allowed;
use crate::server::session::routes::rejected;
use crate::server::session::turn_body::parse_turn_body;
use crate::server::session::turn_run::TurnRunError;
use crate::server::session::turn_run::TurnRunMaterials;
use crate::server::session::turn_run::run_and_store_turn;
use crate::server::session::types::RouteBody;
use crate::server::session::types::RouteOutcome;
use crate::server::session::types::RouterContext;
use crate::server::session::types::TurnRouteMaterials;

/// 턴 실행 라우트.
pub async fn turn_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    body_text: &str,
    materials: &TurnRouteMaterials<'_>,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let Ok(body) = parse_turn_body(body_text) else {
        return rejected(Rejection::BodyRejected);
    };
    if let Err(rejection) = check_scope(materials.project_dir, session_id) {
        return rejected(rejection);
    }
    let run_materials = TurnRunMaterials::from_route(materials);
    match run_and_store_turn(&run_materials, session_id, &body).await {
        Ok(turn) => allowed(RouteBody::Turned(turn_body(session_id, &turn))),
        Err(TurnRunError::PrepareFailed) => rejected(Rejection::TurnPrepareFailed),
        Err(TurnRunError::StoreFailed) => rejected(Rejection::TurnStoreFailed),
        Err(TurnRunError::BudgetExceeded) => RouteOutcome {
            status: 402,
            rejection: None,
            body: None,
        },
    }
}
