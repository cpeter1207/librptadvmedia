//! Drive the public table with the same checked language package as the renderer tests.
use super::*;
use crate::messages::ENGLISH;

fn api() -> &'static rptadv_media_catalog_descriptor {
    // SAFETY: the immutable descriptor lives for the lifetime of this executable.
    unsafe { &*rptadv_media_catalog_descriptor_v1() }
}

const NONE: rptadv_catalog_text = rptadv_catalog_text {
    data: ptr::null(),
    len: 0,
};
fn span(value: &str) -> rptadv_catalog_text {
    rptadv_catalog_text {
        data: value.as_ptr(),
        len: value.len(),
    }
}
fn plain(value: &str) -> rptadv_catalog_forms {
    rptadv_catalog_forms {
        text: span(value),
        tts: span(value),
        morse: span(value),
    }
}
unsafe extern "C" fn collect(context: *mut c_void, forms: rptadv_catalog_forms) {
    // SAFETY: tests supply an exclusive vector and copy all bytes before returning.
    let values = unsafe { &mut *context.cast::<Vec<[String; 3]>>() };
    values.push([forms.text, forms.tts, forms.morse].map(|s| {
        let bytes = unsafe { std::slice::from_raw_parts(s.data, s.len) };
        std::str::from_utf8(bytes).unwrap().to_owned()
    }));
}
fn format(
    catalog: *const c_void,
    id: &str,
    args: &[rptadv_catalog_argument],
) -> Result<[String; 3], i32> {
    let mut output: Vec<[String; 3]> = Vec::new();
    let code = unsafe {
        api().format.unwrap()(
            catalog,
            span(id),
            args.as_ptr(),
            args.len(),
            Some(collect),
            ptr::from_mut(&mut output).cast(),
        )
    };
    if code == RPTADV_CATALOG_OK {
        assert_eq!(output.len(), 1);
        Ok(output.pop().unwrap())
    } else {
        assert!(output.is_empty());
        Err(code)
    }
}

#[test]
fn catalog_descriptor_prepares_independent_generations_and_reports_optional_warnings() {
    let a = api();
    assert_eq!(a.struct_size as usize, size_of_val(a));
    assert_eq!(a.abi_version, 1);
    assert_eq!(a.capability, *b"rptadv.catalog\0\0");
    let mut snapshot = ptr::null_mut();
    let mut english = ptr::null_mut();
    let mut fallback = ptr::null_mut();
    unsafe {
        assert_eq!(a.capture.unwrap()(&mut snapshot), 0);
        assert!(!snapshot.is_null());
        assert_eq!(a.prepare.unwrap()(snapshot, span("en-US"), &mut english), 0);
        assert_eq!(
            a.prepare.unwrap()(snapshot, span("fr-CA"), &mut fallback),
            0
        );
        a.release.unwrap()(snapshot);
        let mut info = rptadv_catalog_info {
            speech_is_english: 0,
            warning_count: usize::MAX,
        };
        assert_eq!(a.inspect.unwrap()(english, &mut info), 0);
        assert_eq!(info.warning_count, 0);
        assert_eq!(info.speech_is_english, 1);
        assert_eq!(a.inspect.unwrap()(fallback, &mut info), 0);
        assert_eq!(info.warning_count, 1);
        let mut diagnostic = NONE;
        assert_eq!(a.warning.unwrap()(fallback, 0, &mut diagnostic), 0);
        assert_eq!(
            std::slice::from_raw_parts(diagnostic.data, diagnostic.len),
            b"catalog unavailable"
        );
        let baseline = format(english, "no-links", &[]).unwrap();
        a.destroy.unwrap()(english);
        assert_eq!(format(fallback, "no-links", &[]).unwrap(), baseline);
        a.destroy.unwrap()(fallback);
    }
}

#[test]
fn supplied_pack_is_independent_and_retains_numeric_and_separate_audience_arguments() {
    let mut catalog = ptr::null_mut();
    let mut info = rptadv_catalog_info {
        speech_is_english: 1,
        warning_count: 0,
    };
    let custom = String::from("voice-unread =\n    .text = { $callsign } : { $count }");
    let a = api();
    unsafe {
        assert_eq!(
            a.from_sources.unwrap()(span("fr-CA"), span(ENGLISH), span(&custom), &mut catalog),
            0
        );
        drop(custom);
        assert_eq!(a.inspect.unwrap()(catalog, &mut info), 0);
        assert_eq!(info.speech_is_english, 0);
        assert!(info.warning_count > 0);
    }
    let person = rptadv_catalog_argument {
        name: span("callsign"),
        kind: RPTADV_CATALOG_FORMS,
        number: 0.0,
        forms: rptadv_catalog_forms {
            text: span("{ $count }"),
            tts: span("K,1,A,B,C"),
            morse: span("K1ABC"),
        },
    };
    let count = rptadv_catalog_argument {
        name: span("count"),
        kind: RPTADV_CATALOG_NUMBER,
        number: 1.0,
        forms: plain(""),
    };
    let mut args = [person, count];
    for n in [1, 3] {
        args[1].number = f64::from(n);
        let forms = format(catalog, "voice-unread", &args).unwrap();
        assert_eq!(forms[0], format!("{{ $count }} : {n}"));
        let label = if n == 1 {
            "one new message."
        } else {
            "3 new messages."
        };
        assert_eq!(forms[1], format!("K,1,A,B,C has {label}"));
        assert_eq!(forms[2], format!("K1ABC has {label}"));
    }
    unsafe { a.destroy.unwrap()(catalog) };
}

#[test]
fn rejected_input_never_publishes_a_catalog_or_calls_a_sink() {
    let a = api();
    const INVALID: i32 = RPTADV_CATALOG_INVALID_REQUEST;
    let blank = ptr::null_mut();
    let bad = rptadv_catalog_text { len: 1, ..NONE };
    let invalid_utf8 = rptadv_catalog_text {
        data: b"\xff".as_ptr(),
        len: 1,
    };
    let oversized = rptadv_catalog_text {
        len: usize::MAX,
        ..span("x")
    };
    let mut slot = ptr::dangling_mut();
    let locale = span("en-US");
    let mut info = rptadv_catalog_info {
        speech_is_english: 0,
        warning_count: 0,
    };
    let mut diagnostic = NONE;
    unsafe {
        assert_eq!(a.capture.unwrap()(ptr::null_mut()), INVALID);
        assert_eq!(
            a.from_sources.unwrap()(locale, span(ENGLISH), NONE, ptr::null_mut()),
            INVALID
        );
        let mut snapshot = ptr::null_mut();
        assert_eq!(a.capture.unwrap()(&mut snapshot), 0);
        assert_eq!(
            a.prepare.unwrap()(snapshot, invalid_utf8, &mut slot),
            INVALID
        );
        assert!(slot.is_null());
        a.release.unwrap()(snapshot);
        assert_eq!(
            a.from_sources.unwrap()(locale, invalid_utf8, NONE, &mut slot),
            RPTADV_CATALOG_INVALID_ENGLISH
        );
        assert!(slot.is_null());
        a.release.unwrap()(blank);
        a.destroy.unwrap()(blank);
        assert_eq!(a.prepare.unwrap()(blank, locale, &mut slot), INVALID);
        assert!(slot.is_null());
        for invalid in [bad, invalid_utf8, oversized] {
            slot = ptr::dangling_mut();
            assert_eq!(
                a.from_sources.unwrap()(invalid, span(ENGLISH), NONE, &mut slot),
                INVALID
            );
            assert!(slot.is_null());
        }
        assert_eq!(
            a.from_sources.unwrap()(locale, span(ENGLISH), bad, &mut slot),
            INVALID
        );
        assert_eq!(
            a.from_sources.unwrap()(locale, NONE, NONE, &mut slot),
            RPTADV_CATALOG_INVALID_ENGLISH
        );
        assert!(slot.is_null());
        assert_eq!(
            a.from_sources.unwrap()(locale, span(ENGLISH), NONE, &mut slot),
            0
        );
        assert_eq!(a.inspect.unwrap()(blank, &mut info), INVALID);
        assert_eq!(a.inspect.unwrap()(slot, ptr::null_mut()), INVALID);
        assert_eq!(a.warning.unwrap()(blank, 0, &mut diagnostic), INVALID);
        assert_eq!(a.warning.unwrap()(slot, 0, ptr::null_mut()), INVALID);
        assert_eq!(a.warning.unwrap()(slot, 0, &mut diagnostic), INVALID);
        assert_eq!(
            a.format.unwrap()(slot, span("no-links"), ptr::null(), 0, None, blank),
            INVALID
        );
        assert_eq!(
            a.format.unwrap()(slot, span("no-links"), ptr::null(), 1, Some(collect), blank),
            INVALID
        );
    }
    let peer = rptadv_catalog_argument {
        name: span("peer"),
        kind: RPTADV_CATALOG_FORMS,
        number: 0.0,
        forms: plain("1000"),
    };
    assert_eq!(format(blank, "no-links", &[]), Err(INVALID));
    assert_eq!(format(slot, "bad id", &[]), Err(INVALID));
    assert_eq!(
        format(slot, "unknown", &[]),
        Err(RPTADV_CATALOG_INVALID_MESSAGE)
    );
    assert_eq!(
        format(slot, "peer-connected-local", &[peer, peer]),
        Err(INVALID)
    );
    for wrong in [
        rptadv_catalog_argument {
            name: span(""),
            ..peer
        },
        rptadv_catalog_argument { kind: 42, ..peer },
        rptadv_catalog_argument {
            kind: RPTADV_CATALOG_NUMBER,
            number: f64::NAN,
            ..peer
        },
        rptadv_catalog_argument {
            forms: rptadv_catalog_forms {
                morse: invalid_utf8,
                ..peer.forms
            },
            ..peer
        },
    ] {
        assert_eq!(format(slot, "peer-connected-local", &[wrong]), Err(INVALID));
    }
    let long = "x".repeat(128);
    let long_peer = rptadv_catalog_argument {
        forms: plain(&long),
        ..peer
    };
    assert_eq!(
        format(slot, "peer-connected-local", &[long_peer]),
        Err(RPTADV_CATALOG_TOO_LONG)
    );
    unsafe { a.destroy.unwrap()(slot) };
}

#[path = "projection_abi.rs"]
mod linking;
