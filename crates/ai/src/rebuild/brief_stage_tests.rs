//! A build run that is one stage of the method (#2186).

use super::*;
use craft_anything_engine::workspace::BuildStage;

fn stage_brief(ws: &Workspace, k: &str, deep: bool, stage: BuildStage) -> String {
    let cx = BriefCx { ws, deep, ghidra: false, editor: None, assets: false, image_model: None, sees_pictures: true, sandboxed: false };
    super::super::stage_brief(kind(k).as_ref(), &cx, stage, None)
}

#[test]
fn a_stage_brief_holds_only_its_own_stage_of_the_method() {
    let d = tempfile::tempdir().unwrap();
    let ws = Workspace::create(d.path(), "x", "A snake game", TargetRef::None).unwrap();
    for deep in [false, true] {
        for stage in BuildStage::ALL {
            let b = stage_brief(&ws, "game", deep, stage);
            assert!(b.contains(&stage_step(stage, deep)), "{stage:?} brief has its own step");
            assert!(b.contains(RULES), "{stage:?} brief keeps the rules");
            for other in BuildStage::ALL.into_iter().filter(|o| *o != stage) {
                assert!(!b.contains(&stage_step(other, deep)), "{stage:?} brief leaves out the {other:?} step");
            }
            assert!(!b.contains(&steps(deep)), "{stage:?} brief leaves out the whole method");
        }
    }
}

#[test]
fn only_the_studying_stages_are_told_to_study_or_decompile_the_original() {
    let d = tempfile::tempdir().unwrap();
    let ws = Workspace::create(d.path(), "x", "A snake game", TargetRef::Local { path: d.path().join("game.exe") }).unwrap();
    let study = ["native_function_pseudocode", "core_target_open", "capture/README.md"];
    for stage in BuildStage::ALL {
        let b = stage_brief(&ws, "game", true, stage);
        let studies = matches!(stage, BuildStage::Investigate | BuildStage::Map);
        for word in study {
            assert_eq!(b.contains(word), studies, "{stage:?} brief and {word}");
        }
    }
}
