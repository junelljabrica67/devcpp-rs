//! Builds the ranked suggestion list for a completion context.

use super::*;

pub(super) fn custom_for_context(
    s: &Settings,
    kind: Kind,
    prefix: &str,
    lower: &str,
    show_all: bool,
) -> Vec<Completion> {
    let mut out = Vec::new();
    for c in &s.custom_completions {
        let Some(item) = custom_completion(c) else {
            continue;
        };
        if item.kind != kind {
            continue;
        }
        if match_score(
            &item.label,
            prefix,
            lower,
            s.completion_fuzzy,
            show_all,
            s.theme_config.ac_case_sensitive,
        )
        .is_some()
        {
            out.push(item);
        }
    }
    out
}

/// Builds matching completions for a detected context using the current
/// completion settings (custom entries, fuzzy matching and item limit).
pub fn suggest_in_context_with_settings(
    files: &[(String, String)],
    context: &CompletionContext,
    show_all: bool,
    s: &Settings,
) -> Vec<Completion> {
    let prefix = context.prefix.as_str();
    let lower = prefix.to_lowercase();
    let fuzzy = s.completion_fuzzy;
    let limit = s.completion_max_items.clamp(1, 500) as usize;
    let score = |label: &str| {
        match_score(
            label,
            prefix,
            &lower,
            fuzzy,
            show_all,
            s.theme_config.ac_case_sensitive,
        )
    };
    match context.kind {
        ContextKind::Directive => {
            let mut out = custom_for_context(s, Kind::Directive, prefix, &lower, show_all);
            let mut seen: HashSet<String> = out.iter().map(|c| c.label.clone()).collect();
            let mut builtins: Vec<Completion> = PREPROCESSOR
                .iter()
                .enumerate()
                .filter(|(_, (name, _, _))| {
                    score(name).is_some() && seen.insert((*name).to_string())
                })
                .map(|(i, &(name, sig, desc))| {
                    let mut c = Completion::new(name, Kind::Directive, sig, desc, i.min(254) as u8);
                    if name != "else" && name != "endif" {
                        c.insert = format!("{name} ");
                    }
                    c
                })
                .collect();
            builtins.append(&mut out);
            builtins.sort_by_key(|c| {
                let tier = score(&c.label).unwrap_or(255);
                (tier, c.rank, c.label.to_lowercase())
            });
            builtins.truncate(limit);
            return builtins;
        }
        ContextKind::Header { delim, open } => {
            let mut seen = HashSet::new();
            let mut items: Vec<(u8, bool, String, Completion)> = Vec::new();
            for c in custom_for_context(s, Kind::Header, prefix, &lower, show_all) {
                if seen.insert(c.label.clone()) {
                    let tier = score(&c.label).unwrap_or(255);
                    items.push((tier, true, c.label.to_lowercase(), c));
                }
            }
            let (left, right) = match delim {
                IncludeDelim::Angle => ('<', '>'),
                IncludeDelim::Quote => ('"', '"'),
            };
            for &name in HEADERS {
                let Some(tier) = score(name) else { continue };
                if !seen.insert(name.to_string()) {
                    continue;
                }
                let mut c = Completion::new(
                    name,
                    Kind::Header,
                    &format!("#include {left}{name}{right}"),
                    "Standard or system header",
                    0,
                );
                if !open {
                    c.insert = format!("{left}{name}{right}");
                }
                items.push((tier, false, name.to_lowercase(), c));
            }
            items.sort_by_key(|(tier, custom, lower_label, _)| {
                (*tier, !*custom, lower_label.clone())
            });
            return items
                .into_iter()
                .map(|(_, _, _, c)| c)
                .take(limit)
                .collect();
        }
        ContextKind::Normal => {}
    }

    let mut seen = HashSet::new();
    let mut all = Vec::new();
    // Custom entries come first so they override built-in labels.
    for c in &s.custom_completions {
        let Some(mut completion) = custom_completion(c) else {
            continue;
        };
        if !matches!(
            completion.kind,
            Kind::Value | Kind::Keyword | Kind::Function | Kind::Type | Kind::Macro
        ) {
            continue;
        }
        completion.rank = 0;
        if seen.insert(completion.label.clone()) {
            all.push(completion);
        }
    }
    for (index, (name, code)) in files.iter().enumerate() {
        for mut completion in symbol_completions(name, code) {
            completion.rank = if index == 0 { 0 } else { 1 };
            if seen.insert(completion.label.clone()) {
                all.push(completion);
            }
        }
    }
    for &(label, kind, signature, description) in LIBRARY {
        if seen.insert(label.to_string()) {
            all.push(Completion::new(label, kind, signature, description, 2));
        }
    }
    for &(label, description) in KEYWORDS {
        if seen.insert(label.to_string()) {
            all.push(Completion::new(label, Kind::Keyword, label, description, 3));
        }
    }

    let mut filtered: Vec<(u8, Completion)> = all
        .into_iter()
        .filter_map(|c| score(&c.label).map(|tier| (tier, c)))
        .collect();
    filtered.sort_by_key(|(tier, c)| (c.rank, *tier, c.label.to_lowercase()));
    filtered.into_iter().map(|(_, c)| c).take(limit).collect()
}

/// Builds matching completions for a detected context using default settings.
#[cfg(test)]
pub fn suggest_in_context(
    files: &[(String, String)],
    context: &CompletionContext,
    show_all: bool,
) -> Vec<Completion> {
    let settings = Settings::defaults();
    suggest_in_context_with_settings(files, context, show_all, &settings)
}

/// Builds matching completions. `files` should list the active file first.
#[cfg(test)]
pub fn suggest(files: &[(String, String)], prefix: &str, show_all: bool) -> Vec<Completion> {
    let context = CompletionContext {
        start: 0,
        prefix: prefix.to_string(),
        kind: ContextKind::Normal,
    };
    suggest_in_context(files, &context, show_all)
}
