// SPDX-FileCopyrightText: 2026 Tom Dwyer
// SPDX-License-Identifier: GPL-3.0-or-later

use slint_keyos_platform::gui_server_api::navigation::qrscanner::ScanQrResult;

#[derive(Debug, PartialEq, Eq)]
pub enum ScanError {
    Invalid,
    TooLong,
    Scanner,
}

// Match TitledInput's default and Utils.shorten-string: Unicode scalar values,
// not bytes or graphemes. Reject rather than invoke the editor's clipping path.
const PASSWORD_CHARACTER_LIMIT: usize = 100;

pub fn password_from_scan<E>(scan: Result<Option<ScanQrResult>, E>) -> Result<Option<String>, ScanError> {
    let data = match scan.map_err(|_| ScanError::Scanner)? {
        // Both native cancellation paths preserve the complete draft and context.
        None | Some(ScanQrResult::LeftClicked) => return Ok(None),
        Some(ScanQrResult::Qr { data, .. }) => data,
        Some(ScanQrResult::Ur2 { .. } | ScanQrResult::RightClicked | ScanQrResult::ButtonClicked) => {
            return Err(ScanError::Invalid);
        }
    };
    let password = String::from_utf8(data).map_err(|_| ScanError::Invalid)?;
    if password.is_empty() {
        return Err(ScanError::Invalid);
    }
    if password.chars().count() > PASSWORD_CHARACTER_LIMIT {
        return Err(ScanError::TooLong);
    }
    // The existing password validator only rejects empty strings. Preserve all
    // UTF-8, including controls and spaces; do not infer URI or credential formats.
    Ok(Some(password))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(bytes: &[u8]) -> Result<Option<String>, ScanError> {
        password_from_scan(Ok::<_, ()>(Some(ScanQrResult::new_qr(bytes))))
    }

    #[test]
    fn preserves_exact_utf8_including_whitespace_and_controls() {
        for text in [
            " x!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ ",
            "密碼🔑é e\u{301}",
            "https://dummy.invalid/?x=1",
            "\t\r\n\0dummy\u{7f}",
            "   ",
        ] {
            assert_eq!(scan(text.as_bytes()), Ok(Some(text.into())));
        }
    }

    #[test]
    fn matches_input_unicode_character_limit_without_clipping() {
        for text in ["a".repeat(100), "🔑".repeat(100), "é".repeat(99) + " "] {
            assert_eq!(scan(text.as_bytes()), Ok(Some(text)));
        }
        for text in ["a".repeat(101), "🔑".repeat(101), "e\u{301}".repeat(51)] {
            assert_eq!(scan(text.as_bytes()), Err(ScanError::TooLong));
        }
    }

    #[test]
    fn rejects_empty_non_utf8_and_ur_payloads() {
        assert_eq!(scan(b""), Err(ScanError::Invalid));
        assert_eq!(scan(&[0xff, 0xfe]), Err(ScanError::Invalid));
        assert_eq!(
            password_from_scan(Ok::<_, ()>(Some(ScanQrResult::new_ur2("bytes".into(), b"dummy")))),
            Err(ScanError::Invalid)
        );
        for result in [ScanQrResult::RightClicked, ScanQrResult::ButtonClicked] {
            assert_eq!(password_from_scan(Ok::<_, ()>(Some(result))), Err(ScanError::Invalid));
        }
    }

    #[test]
    fn cancellation_is_not_an_error_and_scanner_errors_have_no_payload() {
        assert_eq!(password_from_scan(Ok::<_, ()>(None)), Ok(None));
        assert_eq!(password_from_scan(Ok::<_, ()>(Some(ScanQrResult::LeftClicked))), Ok(None));
        assert_eq!(password_from_scan(Err::<Option<ScanQrResult>, _>("dummy")), Err(ScanError::Scanner));
    }

    // These checks only cover source wiring, not rendered layout or event dispatch.
    #[test]
    fn scan_updates_only_local_drafts_and_resets_the_inner_eye() {
        let create = include_str!("../ui/pages/password/page.slint");
        let details = include_str!("../ui/pages/details/page.slint");
        for (source, assignment) in [
            (create, "new-seed.password.password = scan.password;"),
            (details, "new-password = scan.password;"),
        ] {
            let (_, action) = source.split_once("let scan = CB.scan-password-qr();").unwrap();
            let (action, _) = action.split_once("result = scan.result;").unwrap();
            assert!(action.contains("if (scan.result.success && scan.password != \"\")"));
            let mask = action.find("password-input.show-password = false;").unwrap();
            assert!(mask < action.find(assignment).unwrap());
            assert!(!action.contains("Navigate."));
            assert!(!action.contains("CB.save("));
            assert!(!action.contains("CB.edit-password("));
            assert!(source.contains("password-input := TitledInput {"));
            assert!(source.contains("icon: \"camera\";"));
            assert!(!source.contains("action-icon:"));
        }
        let guard = "seed.seed-type == SeedViewType.password && props.version == EditPageVersion.edit";
        assert!(details.contains(&format!("if {guard}: VerticalLayout {{")));
        assert!(details.contains(&format!("if ({guard}) {{")));
        assert!(details.contains("text: new-password;"));
        let titled_input = include_str!("../../../ui/ui/widgets/titled-input.slint");
        assert!(
            titled_input.contains(&format!("in property <int> character-limit: {PASSWORD_CHARACTER_LIMIT};"))
        );
        assert!(titled_input.contains("in-out property <bool> show-password: false;"));
        assert!(titled_input.contains("show-password <=> root.show-password;"));
    }
}
