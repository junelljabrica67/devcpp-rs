//! Tests for project files and layouts.

use super::*;

#[test]
fn keeps_unknown_keys_and_handles_units() {
    let mut p = Project::parse("/p/x.dev".into(),
        "[Project]\nName=x\nUnitCount=2\nIcon=a.ico\nLinker=-lm_@@_\n[Unit1]\nFileName=src\\a.cpp\n[Unit2]\nFileName=a.h\n");
    assert_eq!(
        p.files(),
        [PathBuf::from("/p/src/a.cpp"), PathBuf::from("/p/a.h")]
    );
    assert_eq!(p.sources(), [PathBuf::from("/p/src/a.cpp")]);
    assert_eq!(p.flags("Linker"), "-lm");
    p.add(Path::new("/p/b.c"));
    p.add(Path::new("/p/b.c"));
    p.remove(0);
    assert_eq!(
        p.files(),
        [PathBuf::from("/p/a.h"), PathBuf::from("/p/b.c")]
    );
    assert_eq!(p.get("Project", "Icon"), Some("a.ico"));
    assert!(p.is_modified());
}

#[test]
fn loading_marks_missing_units_modified_and_keeps_them() {
    let dir = std::env::temp_dir().join(format!("devcpp-missing-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let present = dir.join("present.cpp");
    std::fs::write(&present, "int main() { return 0; }\n").unwrap();
    let dev = dir.join("p.dev");
    std::fs::write(&dev, "[Project]\nName=p\nUnitCount=2\n[Unit1]\nFileName=gone.cpp\n[Unit2]\nFileName=present.cpp\n").unwrap();
    let p = Project::load(dev).unwrap();
    assert!(p.is_modified());
    assert_eq!(p.missing_files(), vec![dir.join("gone.cpp")]);
    // The missing unit is kept so saving the project never drops it.
    assert_eq!(p.files(), vec![dir.join("gone.cpp"), present]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn layout_round_trip_and_preserves_extra_keys() {
    let dir = std::env::temp_dir().join(format!("devcpp-layout-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let dev = dir.join("p.dev");
    let p = Project::parse(
        dev.clone(),
        "[Project]\nName=p\nUnitCount=2\n[Unit1]\nFileName=a.cpp\n[Unit2]\nFileName=b.cpp\n",
    );
    let layout_path = dir.join("p.layout");
    std::fs::write(
        &layout_path,
        "[Editors]\nOrder=0\nFocused=0\nUnknown=keep\n[Other]\nValue=1\n",
    )
    .unwrap();
    let loaded = p.load_layout();
    assert_eq!(loaded.order, vec![0]);
    assert_eq!(loaded.focused, Some(0));
    let mut units = HashMap::new();
    units.insert(
        1,
        UnitLayout {
            cursor_row: 7,
            cursor_col: 3,
            top_line: 4,
            left_char: 2,
        },
    );
    p.save_layout(&[1, 0], Some(0), &units).unwrap();
    let saved = std::fs::read_to_string(&layout_path).unwrap();
    assert!(saved.contains("Unknown=keep"));
    assert!(saved.contains("[Other]"));
    let loaded = p.load_layout();
    assert_eq!(loaded.order, vec![1, 0]);
    assert_eq!(loaded.focused, Some(0));
    assert_eq!(
        loaded.units[&1],
        UnitLayout {
            cursor_row: 7,
            cursor_col: 3,
            top_line: 4,
            left_char: 2
        }
    );
    p.save_unit_layout(
        0,
        UnitLayout {
            cursor_row: 9,
            cursor_col: 5,
            top_line: 2,
            left_char: 1,
        },
    )
    .unwrap();
    let loaded = p.load_layout();
    assert_eq!(loaded.units[&0].cursor_row, 9);
    assert_eq!(loaded.units[&1].cursor_row, 7);
    let _ = std::fs::remove_dir_all(&dir);
}
