//! 압축 직전 재주입 판정 시험. 지시가 싣혀 있지 않으면 재주입이 필요함을 확인한다.

use snap_core::agent::instruction_index::reinject::ReinjectCheck;
use snap_core::agent::instruction_index::reinject::needs_reinjection;

#[test]
fn missing_instructions_need_reinjection() {
    let check = ReinjectCheck {
        instructions_present: false,
    };

    assert!(
        needs_reinjection(&check),
        "instructions that are not in the request must be reinjected"
    );
}

#[test]
fn present_instructions_do_not_need_reinjection() {
    let check = ReinjectCheck {
        instructions_present: true,
    };

    assert!(
        !needs_reinjection(&check),
        "instructions already carried need no reinjection"
    );
}
