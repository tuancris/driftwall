//! Every built-in wallpaper (and the user template) must parse and validate,
//! so a broken shader is caught in CI rather than on someone's desktop.

use driftwall_core::library::{builtins, compose, Wallpaper, TEMPLATE};
use std::borrow::Cow;

fn validate(w: &Wallpaper) {
    let src = compose(w);
    let module = naga::front::wgsl::parse_str(&src)
        .unwrap_or_else(|e| panic!("{} failed to parse:\n{}", w.id, e.emit_to_string(&src)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::PUSH_CONSTANT,
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{} failed to validate:\n{}", w.id, e.emit_to_string(&src)));
}

#[test]
fn builtin_shaders_are_valid() {
    let all = builtins();
    assert!(!all.is_empty());
    for w in &all {
        validate(w);
    }
}

#[test]
fn template_is_valid() {
    validate(&Wallpaper {
        id: "template".into(),
        name: "Template".into(),
        source: Cow::Borrowed(TEMPLATE),
        builtin: false,
    });
}
