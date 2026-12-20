//! Tests for completion matching, contexts and popup layout.

use super::popup::kind_color;
use super::*;

#[test]
fn finds_prefix_and_non_code_contexts() {
    assert_eq!(identifier_before("int value = foo", 16), (12, "foo".into()));
    assert_eq!(identifier_before("añ bc", 3), (3, "".into()));
    assert_eq!(identifier_before("añ bc", 2), (0, "añ".into()));
    assert!(!in_comment_or_string("int x = 1; // hi", 10));
    assert!(in_comment_or_string("int x = 1; // hi", 14));
    assert!(in_comment_or_string("x = \"hello", 7));
    assert!(in_comment_or_string("/* x */ y", 3));
    assert!(!in_comment_or_string("/* x */ y", 9));
}

#[test]
fn extracts_signature_and_doc() {
    let code = "/// Adds two numbers.\nint add(int a, int b) {\n    return a + b;\n}\n";
    let found = symbol_completions("main.cpp", code);
    let add = found.iter().find(|c| c.label == "add").unwrap();
    assert_eq!(add.kind, Kind::Function);
    assert_eq!(add.insert, "add()");
    assert_eq!(add.signature, "int add(int a, int b)");
    assert_eq!(add.description, "Adds two numbers.");
}

#[test]
fn completes_directives_headers_and_includes() {
    let files: Vec<(String, String)> = Vec::new();
    let ctx = context_at("#inc", 4);
    assert_eq!(ctx.kind, ContextKind::Directive);
    assert_eq!(ctx.start, 1);
    let items = suggest_in_context(&files, &ctx, false);
    assert_eq!(items[0].label, "include");
    assert_eq!(items[0].kind, Kind::Directive);

    let ctx = context_at("#include <io", 12);
    assert_eq!(ctx.start, 10);
    assert_eq!(ctx.prefix, "io");
    let items = suggest_in_context(&files, &ctx, false);
    assert!(items.iter().any(|c| c.label == "iostream"));
    assert!(items.iter().all(|c| c.kind == Kind::Header));
    assert_eq!(
        items.iter().find(|c| c.label == "ios").unwrap().insert,
        "ios"
    );

    let ctx = context_at("#include \"ve", 12);
    assert_eq!(ctx.prefix, "ve");
    let items = suggest_in_context(&files, &ctx, false);
    assert_eq!(items[0].label, "vector");

    let ctx = context_at("#include ", 9);
    assert!(matches!(ctx.kind, ContextKind::Header { open: false, .. }));
    let items = suggest_in_context(&files, &ctx, true);
    assert!(items.iter().any(|c| c.insert == "<iostream>"));

    let ctx = context_at("#include vec", 12);
    assert_eq!(
        ctx.kind,
        ContextKind::Header {
            delim: IncludeDelim::Angle,
            open: false
        }
    );
    assert_eq!(ctx.start, 9);
    let items = suggest_in_context(&files, &ctx, false);
    assert_eq!(items[0].label, "vector");
    assert_eq!(items[0].insert, "<vector>");

    let items = suggest_in_context(&files, &context_at("#inc", 4), false);
    assert_eq!(items[0].insert, "include ");
}

#[test]
fn custom_completions_kinds_caret_and_override() {
    let mut s = Settings::defaults();
    s.completion_fuzzy = false;
    s.custom_completions = vec![
        CustomCompletion::new("my_func", "my_func($0);\n", "My helper", "function"),
        CustomCompletion::new("my_kw", "", "Falls back to label", "keyword"),
        CustomCompletion::new("my_var", "my_var = 10;", "Identifier", "identifier"),
        CustomCompletion::new("bad", "", "", "unknown"),
    ];
    let files: Vec<(String, String)> =
        vec![("main.cpp".into(), "int my_func_old() { return 0; }".into())];
    let ctx = context_at("my_", 3);
    let items = suggest_in_context_with_settings(&files, &ctx, false, &s);
    let f = items.iter().find(|c| c.label == "my_func").unwrap();
    assert_eq!(f.kind, Kind::Function);
    assert_eq!(f.insert, "my_func();\n");
    assert_eq!(f.cursor_back, 3);
    assert_eq!(f.description, "My helper");
    let kw = items.iter().find(|c| c.label == "my_kw").unwrap();
    assert_eq!(kw.kind, Kind::Keyword);
    assert_eq!(kw.insert, "my_kw");
    assert_eq!(kw.cursor_back, 0);
    let var = items.iter().find(|c| c.label == "my_var").unwrap();
    assert_eq!(var.kind, Kind::Value);
    assert_eq!(var.insert, "my_var = 10;");
    let bad = suggest_in_context_with_settings(&files, &context_at("ba", 2), false, &s);
    assert_eq!(
        bad.iter().find(|c| c.label == "bad").unwrap().kind,
        Kind::Value
    );
    // Directives and headers only pull custom entries of the same kind.
    let inc = context_at("#include <my", 12);
    let headers = suggest_in_context_with_settings(&files, &inc, false, &s);
    assert!(headers.iter().all(|c| c.kind == Kind::Header));
}

#[test]
fn fuzzy_and_max_items_follow_settings() {
    let files: Vec<(String, String)> = Vec::new();
    let ctx = context_at("clc", 3);
    let mut s = Settings::defaults();
    let fuzzy = suggest_in_context_with_settings(&files, &ctx, false, &s);
    assert!(fuzzy.iter().any(|c| c.label == "calloc"));
    s.completion_fuzzy = false;
    let strict = suggest_in_context_with_settings(&files, &ctx, false, &s);
    assert!(!strict.iter().any(|c| c.label == "calloc"));
    s.completion_max_items = 3;
    let limited = suggest_in_context_with_settings(&files, &context_at("", 0), true, &s);
    assert_eq!(limited.len(), 3);
    let limited = suggest_in_context_with_settings(&files, &context_at("s", 1), false, &s);
    assert_eq!(limited.len(), 3);
}

#[test]
fn filters_and_puts_current_file_first() {
    let files = vec![
        (
            "main.cpp".into(),
            "int local_function() { return 0; }".into(),
        ),
        ("other.cpp".into(), "int local_other() { return 0; }".into()),
    ];
    let mut strict = Settings::defaults();
    strict.completion_fuzzy = false;
    let ctx = context_at("loc", 3);
    let all = suggest_in_context_with_settings(&files, &ctx, false, &strict);
    assert_eq!(all[0].label, "local_function");
    assert!(all
        .iter()
        .all(|c| c.label.to_lowercase().starts_with("loc")));
    // With fuzzy matching enabled (the default), subsequences such as
    // `calloc` are offered too, but prefix matches still sort first.
    let fuzzy = suggest_in_context_with_settings(&files, &ctx, false, &Settings::defaults());
    assert!(fuzzy.iter().any(|c| c.label == "calloc"));
    assert_eq!(fuzzy[0].label, "local_function");
    assert!(suggest(&files, "sort", false)
        .iter()
        .any(|c| c.label == "sort"));
    let cout = suggest(&files, "cou", false);
    let cout = cout.iter().find(|c| c.label == "cout").unwrap();
    assert!(cout.description.contains("output stream"));
}

#[test]
fn v8_macro_kind_colors_and_case_sensitivity() {
    use crate::settings::ThemeSettings;
    let mut t = ThemeSettings::default_dark();
    t.ac_color_function = [4, 5, 6, 255];
    t.ac_color_variable = [7, 8, 9, 255];
    t.ac_color_keyword = [10, 11, 12, 255];
    t.ac_color_type = [13, 14, 15, 255];
    t.ac_color_macro = [1, 2, 3, 255];
    assert_eq!(kind_color(Kind::Macro, &t), [1, 2, 3, 255]);
    assert_eq!(kind_color(Kind::Function, &t), [4, 5, 6, 255]);
    assert_eq!(kind_color(Kind::Value, &t), [7, 8, 9, 255]);
    assert_eq!(kind_color(Kind::Keyword, &t), [10, 11, 12, 255]);
    assert_eq!(kind_color(Kind::Directive, &t), [10, 11, 12, 255]);
    assert_eq!(kind_color(Kind::Type, &t), [13, 14, 15, 255]);
    assert_eq!(kind_color(Kind::Header, &t), [13, 14, 15, 255]);

    let mut s = Settings::defaults();
    s.completion_fuzzy = false;
    let files: Vec<(String, String)> =
        vec![("main.cpp".into(), "int MyFunction() { return 0; }".into())];
    let ci = suggest_in_context_with_settings(&files, &context_at("myf", 3), false, &s);
    assert!(ci.iter().any(|c| c.label == "MyFunction"));
    s.theme_config.ac_case_sensitive = true;
    let cs = suggest_in_context_with_settings(&files, &context_at("myf", 3), false, &s);
    assert!(!cs.iter().any(|c| c.label == "MyFunction"));
    let exact = suggest_in_context_with_settings(&files, &context_at("MyF", 3), false, &s);
    assert!(exact.iter().any(|c| c.label == "MyFunction"));

    s.theme_config.ac_case_sensitive = false;
    s.custom_completions = vec![CustomCompletion::new(
        "MY_MACRO",
        "MY_MACRO($0)",
        "Macro helper",
        "macro",
    )];
    let items = suggest_in_context_with_settings(&files, &context_at("MY_", 3), false, &s);
    let m = items.iter().find(|c| c.label == "MY_MACRO").unwrap();
    assert_eq!(m.kind, Kind::Macro);
    assert_eq!(m.insert, "MY_MACRO()");
    assert_eq!(m.cursor_back, 1);
    let nulls = suggest_in_context_with_settings(&files, &context_at("NUL", 3), false, &s);
    assert_eq!(
        nulls.iter().find(|c| c.label == "NULL").unwrap().kind,
        Kind::Macro
    );

    assert_eq!(matched_char_indices("MyMacro", "My", false), vec![0, 1]);
    assert_eq!(matched_char_indices("MyMacro", "mm", false), vec![0, 2]);
    assert_eq!(matched_char_indices("myMacro", "MM", false), vec![0, 2]);
    assert_eq!(matched_char_indices("myMacro", "MM", true), vec![2]);
    assert_eq!(
        matched_char_indices("MyMacro", "zz", false),
        Vec::<usize>::new()
    );
    assert_eq!(
        matched_char_indices("MyMacro", "", false),
        Vec::<usize>::new()
    );

    let c = Completion::new("MyMacro", Kind::Macro, "", "", 0);
    let font = egui::FontId::proportional(12.0);
    let job = item_layout_job(&c, "My", false, font.clone(), &t);
    assert_eq!(job.text, "M  MyMacro");
    let rgb = |v: crate::model::Rgba| egui::Color32::from_rgba_unmultiplied(v[0], v[1], v[2], v[3]);
    assert_eq!(job.sections[0].format.color, rgb([1, 2, 3, 255]));
    assert_eq!(job.sections[1].format.color, rgb(t.ac_popup_text));
    assert_eq!(job.sections[2].format.color, rgb(t.ac_match_highlight));
    assert_eq!(job.sections[3].format.color, rgb(t.ac_match_highlight));
    assert_eq!(job.sections[4].format.color, rgb([1, 2, 3, 255]));
    let selected = item_layout_job(&c, "My", true, font, &t);
    assert_eq!(selected.sections[0].format.color, rgb(t.ac_selected_text));
    assert_eq!(selected.sections[2].format.color, rgb(t.ac_match_highlight));
    assert_eq!(selected.sections[4].format.color, rgb(t.ac_selected_text));
}
