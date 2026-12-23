// The built-in icons: simple line drawings on a 24 by 24 grid, drawn with the
// current text color. Only the ones an app uses are shipped with it.

pub const ICONS: &[(&str, &str)] = &[
    ("alert", r#"<path d="M12 4l9 15.5H3z"/><path d="M12 10v4.5M12 17h.01"/>"#),
    ("arrow-down", r#"<path d="M12 5v14M6 13l6 6 6-6"/>"#),
    ("arrow-left", r#"<path d="M19 12H5M11 6l-6 6 6 6"/>"#),
    ("arrow-right", r#"<path d="M5 12h14M13 6l6 6-6 6"/>"#),
    ("arrow-up", r#"<path d="M12 19V5M6 11l6-6 6 6"/>"#),
    ("bell", r#"<path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 2h-15zM10 20.5a2 2 0 0 0 4 0"/>"#),
    ("bookmark", r#"<path d="M6.5 4h11v16.5L12 16.5l-5.5 4z"/>"#),
    ("calendar", r#"<rect x="3.5" y="5" width="17" height="15.5" rx="2"/><path d="M3.5 10h17M8 3v4M16 3v4"/>"#),
    ("captions", r#"<rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="M10.5 10.6a2 2 0 1 0 0 2.8M17 10.6a2 2 0 1 0 0 2.8"/>"#),
    ("chart", r#"<path d="M5 20v-8M12 20V5M19 20v-5"/>"#),
    ("chat", r#"<path d="M4 5.5h16V16H10l-5 4v-4H4z"/>"#),
    ("check", r#"<path d="M5 12.5l4.5 4.5L19 7.5"/>"#),
    ("chevron-down", r#"<path d="M6 9l6 6 6-6"/>"#),
    ("chevron-right", r#"<path d="M9 6l6 6-6 6"/>"#),
    ("clock", r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>"#),
    ("copy", r#"<rect x="8.5" y="8.5" width="11" height="11" rx="2"/><path d="M15.5 8.5V6A1.5 1.5 0 0 0 14 4.5H6A1.5 1.5 0 0 0 4.5 6v8A1.5 1.5 0 0 0 6 15.5h2.5"/>"#),
    ("dollar", r#"<path d="M12 3.5v17M16 7.5h-5.5a2.75 2.75 0 0 0 0 5.5h3a2.75 2.75 0 0 1 0 5.5H7.5"/>"#),
    ("download", r#"<path d="M12 4v11M7.5 10.5L12 15l4.5-4.5M4.5 15v4.5h15V15"/>"#),
    ("edit", r#"<path d="M4 20l.8-4L16 4.8l3.2 3.2L8 19.2zM13.5 7.3l3.2 3.2"/>"#),
    ("expand", r#"<path d="M4.5 9.5v-5h5M19.5 9.5v-5h-5M4.5 14.5v5h5M19.5 14.5v5h-5"/>"#),
    ("external", r#"<path d="M14 4.5h5.5V10M19.5 4.5L11 13M17.5 13.5v6h-13v-13h6"/>"#),
    ("eye", r#"<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.75"/>"#),
    ("filter", r#"<path d="M4 5.5h16L14 13v5.5l-4-2V13z"/>"#),
    ("flag", r#"<path d="M5.5 20.5v-16M5.5 5h12L15 9l2.5 4h-12"/>"#),
    ("globe", r#"<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.5 2.5 3.5 5.5 3.5 8.5s-1 6-3.5 8.5C9.5 18 8.5 15 8.5 12s1-6 3.5-8.5z"/>"#),
    ("grid", r#"<rect x="4" y="4" width="6.5" height="6.5" rx="1"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1"/>"#),
    ("heart", r#"<path d="M12 20.5S4.5 15.9 4.5 10.3A4.3 4.3 0 0 1 12 7.5a4.3 4.3 0 0 1 7.5 2.8c0 5.6-7.5 10.2-7.5 10.2z"/>"#),
    ("home", r#"<path d="M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z"/>"#),
    ("image", r#"<rect x="3.5" y="5" width="17" height="14" rx="2"/><circle cx="9" cy="10" r="1.5"/><path d="M4 17l5-4.5 3.5 3 3-2.5 4.5 4"/>"#),
    ("info", r#"<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5M12 7.75h.01"/>"#),
    ("list", r#"<path d="M9 6.5h11M9 12h11M9 17.5h11M4.5 6.5h.01M4.5 12h.01M4.5 17.5h.01"/>"#),
    ("lock", r#"<rect x="5" y="10.5" width="14" height="10" rx="2"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>"#),
    ("logout", r#"<path d="M10 4.5H5.5v15H10M14.5 8l4 4-4 4M18.5 12H9"/>"#),
    ("mail", r#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3.5 7l8.5 6 8.5-6"/>"#),
    ("menu", r#"<path d="M4 6.5h16M4 12h16M4 17.5h16"/>"#),
    ("minus", r#"<path d="M5 12h14"/>"#),
    ("moon", r#"<path d="M20 14.5A8.5 8.5 0 1 1 9.5 4 7 7 0 0 0 20 14.5z"/>"#),
    ("more", r#"<circle cx="5.5" cy="12" r=".75"/><circle cx="12" cy="12" r=".75"/><circle cx="18.5" cy="12" r=".75"/>"#),
    ("music", r#"<path d="M9 17.5V6l10-2v11.5"/><circle cx="6.5" cy="17.5" r="2.5"/><circle cx="16.5" cy="15.5" r="2.5"/>"#),
    ("pause", r#"<path d="M8.5 5.5v13M15.5 5.5v13"/>"#),
    ("play", r#"<path d="M7.5 5l11 7-11 7z"/>"#),
    ("plus", r#"<path d="M12 5v14M5 12h14"/>"#),
    ("replay", r#"<path d="M5.2 9.5a7.5 7.5 0 1 1-.7 4M4.5 4.5v5h5"/>"#),
    ("search", r#"<circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4.4-4.4"/>"#),
    ("send", r#"<path d="M20.5 3.5l-17 7 6.5 3 3 6.5zM10 13.5L14.5 9"/>"#),
    ("settings", r#"<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>"#),
    ("share", r#"<circle cx="6.5" cy="12" r="2.5"/><circle cx="17.5" cy="6" r="2.5"/><circle cx="17.5" cy="18" r="2.5"/><path d="M8.7 10.8l6.6-3.6M8.7 13.2l6.6 3.6"/>"#),
    ("star", r#"<path d="M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9-4.3-4.1 5.9-.8z"/>"#),
    ("sun", r#"<circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.6 5.6L7 7M17 17l1.4 1.4M5.6 18.4L7 17M17 7l1.4-1.4"/>"#),
    ("tag", r#"<path d="M4 4.5h7.5L20 13l-7.5 7.5L4 12z"/><path d="M8 8.5h.01"/>"#),
    ("trash", r#"<path d="M4 7h16M9 7V4.5h6V7M6.5 7l.8 12.5h9.4L17.5 7M10 11v5M14 11v5"/>"#),
    ("upload", r#"<path d="M12 15V4M7.5 8.5L12 4l4.5 4.5M4.5 15v4.5h15V15"/>"#),
    ("user", r#"<circle cx="12" cy="8" r="4"/><path d="M4.5 20c.6-3.6 3.6-6 7.5-6s6.9 2.4 7.5 6"/>"#),
    ("users", r#"<circle cx="9" cy="8.5" r="3.5"/><path d="M2.5 20c.5-3.3 3.2-5.5 6.5-5.5s6 2.2 6.5 5.5M15.5 5.2a3.5 3.5 0 0 1 0 6.6M17.5 14.8c2.2.600 3.7 2.5 4 5.2"/>"#),
    ("video", r#"<rect x="3.5" y="6" width="12" height="12" rx="2"/><path d="M15.5 10.5l5-3v9l-5-3"/>"#),
    ("volume", r#"<path d="M4 9.5v5h3.5L12 18.5v-13L7.5 9.5zM15.5 9a4.2 4.2 0 0 1 0 6M18 6.5a7.8 7.8 0 0 1 0 11"/>"#),
    ("volume-off", r#"<path d="M4 9.5v5h3.5L12 18.5v-13L7.5 9.5zM16 9.8l4.5 4.5M20.5 9.8L16 14.3"/>"#),
    ("x", r#"<path d="M6 6l12 12M18 6L6 18"/>"#),
];

/// The icons that are filled in when they are marked active, such as a star.
pub const FILLS: &[&str] = &["bell", "bookmark", "chat", "flag", "heart", "moon", "play", "star"];

/// The class of an icon where it is drawn.
pub fn class(name: &str) -> &'static str {
    if FILLS.contains(&name) { "b-icon b-fill" } else { "b-icon" }
}

/// The name as the compiler stores it, if there is such an icon.
pub fn find(name: &str) -> Option<&'static str> {
    ICONS.iter().find(|i| i.0 == name).map(|i| i.0)
}

pub fn drawing(name: &str) -> &'static str {
    ICONS.iter().find(|i| i.0 == name).map_or("", |i| i.1)
}
