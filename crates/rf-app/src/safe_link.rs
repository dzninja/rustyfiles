//! A click on a link in a previewed document (a Markdown file, an HTML page, a Word document shown as HTML).
//!
//! WHY. Without a handler of its own the text view hands every link to `ShellExecuteW("open", link)`. The document is whatever
//! file was selected, often one just downloaded, so its links are the author's: `\\host\share\setup.exe` and `file:///C:/x.lnk`
//! run a program, `search-ms:` and `ms-msdt:` start Windows tools that phishing pages abuse, and merely opening
//! `\\host\share` signs in to that host with the user's NTLM hash. Here a web address (`http`, `https`) or an e-mail address
//! (`mailto`) still opens in the browser or the mail program, exactly as before. Any other link is not started: rustyfiles shows
//! it and offers to copy it; DirectLook, which shows no dialog, copies it.

use gpui_kit::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkKind {
    /// `http://` or `https://`: opens in the browser.
    Web,
    /// `mailto:`: opens in the mail program.
    Mail,
    /// `#heading`: a place in the same document.
    Anchor,
    /// Anything else: a path, a share, `file:`, another program's scheme.
    Other,
}

/// What `link` is, by its own text only.
pub fn kind(link: &str) -> LinkKind {
    if link.starts_with('#') {
        return LinkKind::Anchor;
    }
    // (a control character in a link is no web address a person typed)
    if link.chars().any(char::is_control) {
        return LinkKind::Other;
    }
    let starts = |prefix: &str| link.get(..prefix.len()).is_some_and(|head| head.eq_ignore_ascii_case(prefix));
    if starts("https://") || starts("http://") {
        LinkKind::Web
    } else if starts("mailto:") {
        LinkKind::Mail
    } else {
        LinkKind::Other
    }
}

/// Whether the click opens a link: the left or the middle button, a key, a tap (the text view's own rule).
fn activates(ev: &ClickEvent) -> bool {
    match ev {
        ClickEvent::Mouse(click) => matches!(click.up.button, MouseButton::Left | MouseButton::Middle),
        ClickEvent::Keyboard(_) => true,
        ClickEvent::Touch(click) => !click.long_press,
    }
}

/// The link as the dialog shows it: no control or reordering character obeyed, and not longer than a few lines.
fn shown(link: &str) -> String {
    const MAX: usize = 300;
    let mut s: String = link
        .chars()
        .take(MAX)
        .map(|c| if c.is_control() || rf_win::localized::is_bidi_control(c) { '\u{FFFD}' } else { c })
        .collect();
    if link.chars().nth(MAX).is_some() {
        s.push('…');
    }
    s
}

/// For a text view in a rustyfiles window (those paint `prompt::current`): `TextView::on_link_click(safe_link::in_app)`.
pub fn in_app(link: &SharedString, ev: &ClickEvent, window: &mut Window, cx: &mut App) {
    if !activates(ev) {
        return;
    }
    match kind(link) {
        LinkKind::Web | LinkKind::Mail => cx.open_url(link),
        LinkKind::Anchor => {}
        LinkKind::Other => {
            let copy = link.to_string();
            crate::prompt::show(
                crate::t!("Bağlantı"),
                Some(format!(
                    "{}\n\n{}",
                    crate::t!("Bu bağlantı bir web adresi değil; önizlemeden açılmaz. Gerekiyorsa kopyalayıp kendiniz açın."),
                    shown(link)
                )),
                None,
                vec![
                    crate::prompt::Button::new(crate::t!("Bağlantıyı kopyala"), crate::prompt::Kind::Primary, move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                        Ok(())
                    }),
                    crate::prompt::Button::cancel(),
                ],
                window,
                cx,
            );
        }
    }
}

/// For a text view in DirectLook's window, which shows no dialog: a link that is not a web or e-mail address is copied, not
/// opened.
pub fn in_look(link: &SharedString, ev: &ClickEvent, _window: &mut Window, cx: &mut App) {
    if !activates(ev) {
        return;
    }
    match kind(link) {
        LinkKind::Web | LinkKind::Mail => cx.open_url(link),
        LinkKind::Anchor => {}
        LinkKind::Other => cx.write_to_clipboard(ClipboardItem::new_string(link.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::{LinkKind, kind, shown};

    #[test]
    fn only_web_and_mail_addresses_open() {
        for web in ["https://example.com/a?b#c", "http://192.168.1.5:8080/", "HTTPS://EXAMPLE.COM"] {
            assert_eq!(kind(web), LinkKind::Web, "{web}");
        }
        assert_eq!(kind("mailto:someone@example.com"), LinkKind::Mail);
        assert_eq!(kind("MailTo:someone@example.com"), LinkKind::Mail);
        assert_eq!(kind("#installation"), LinkKind::Anchor);
        for other in [
            r"\\host\share\setup.exe",
            "//host/share/setup.exe",
            "file:///C:/Users/x/Downloads/a.lnk",
            "file://host/share/a.exe",
            r"C:\Windows\System32\cmd.exe",
            "docs/guide.md",
            "setup.exe",
            "search-ms:query=x&crumb=location:\\\\host\\share",
            "ms-msdt:/id PCWDiagnostic",
            "ms-settings:",
            "javascript:alert(1)",
            r"https:\\host\share\a.exe",
            "https:host",
            " https://example.com",
            "https://example.com/\r\nx",
            "http",
            "",
        ] {
            assert_eq!(kind(other), LinkKind::Other, "{other:?}");
        }
    }

    #[test]
    fn the_dialog_shows_a_link_without_obeying_it() {
        assert_eq!(shown("a\u{202E}exe.txt"), "a\u{FFFD}exe.txt");
        assert_eq!(shown("a\nb"), "a\u{FFFD}b");
        let long = "x".repeat(400);
        let s = shown(&long);
        assert_eq!(s.chars().count(), 301);
        assert!(s.ends_with('…'));
    }
}
