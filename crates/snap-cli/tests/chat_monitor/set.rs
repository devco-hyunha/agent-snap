//! 감시 조합 배선 확인 시험. 프로덕션 조합(언어 혼합 켬)에 표식이들면 감지 결과가 남음.
//! 조합 조립은 코어 정본(`chunk_monitor_set`)을 그대로 재사용.

use snap_core::config::MonitorSettings;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::chunk_monitor_set;

mod materials;

use materials::chunk;

/// 프로덕션 조합(언어 혼합 켬)에 표식이들면 감지 결과가 남음(조합 배선 확인).
#[test]
fn hook_wires_production_chunk_monitor_set() {
    let rules = MonitorSettings::default().rules;
    let mut set = chunk_monitor_set(&rules);

    let detected = set.on_chunk(&chunk("감사합니다 漢字로 씁니다"));

    match detected {
        Detection::Found(hit) => {
            assert_eq!(
                hit.category,
                DetectionCategory::LanguageMix,
                "프로덕션 조합은 언어 혼합을 감지함"
            );
        }
        other => panic!("expected detection, got {other:?}"),
    }
}