use super::*;
use std::{
    ffi::c_void,
    mem::ManuallyDrop,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};
use windows::{
    Win32::{
        Foundation::{DV_E_TYMED, E_FAIL, E_INVALIDARG, E_NOTIMPL, HGLOBAL},
        System::{
            Com::{
                IAdviseSink, IDataObject_Impl, IEnumFORMATETC, IEnumSTATDATA, ISequentialStream,
                ISequentialStream_Impl, STGMEDIUM_0,
            },
            Memory::{GMEM_MOVEABLE, GMEM_ZEROINIT, GlobalAlloc, GlobalLock, GlobalUnlock},
            Ole::{OleInitialize, OleUninitialize},
        },
    },
    core::{Error, HRESULT, IUnknown, Interface, Ref, implement},
};

struct Apartment;
impl Apartment {
    fn new() -> Self {
        // One initialization on the thread running this test, balanced in Drop.
        unsafe { OleInitialize(None) }.unwrap();
        Self
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { OleUninitialize() }
    }
}

#[derive(Clone)]
enum Data {
    Bytes(Vec<u8>),
    NoTerminator,
    Null,
    WrongStream,
    Fail,
    Incompatible,
}
#[derive(Default)]
struct Counts {
    gets: Mutex<Vec<u16>>,
    queries: Mutex<Vec<u16>>,
    released: Arc<AtomicUsize>,
}

// The optional COM release owner frees the underlying native allocation only
// when ReleaseStgMedium releases its IUnknown. The test observes that event.
#[implement(ISequentialStream)]
struct ReleaseOwner {
    handle: HGLOBAL,
    count: Arc<AtomicUsize>,
}
impl Drop for ReleaseOwner {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // No pUnkForRelease here: OLE now owns and frees this allocation.
            let mut owned = STGMEDIUM {
                tymed: TYMED_HGLOBAL.0 as u32,
                u: STGMEDIUM_0 {
                    hGlobal: self.handle,
                },
                ..Default::default()
            };
            unsafe { ReleaseStgMedium(&mut owned) };
        }
        self.count.fetch_add(1, Ordering::SeqCst);
    }
}
impl ISequentialStream_Impl for ReleaseOwner_Impl {
    fn Read(&self, _: *mut c_void, _: u32, _: *mut u32) -> HRESULT {
        E_NOTIMPL
    }
    fn Write(&self, _: *const c_void, _: u32, _: *mut u32) -> HRESULT {
        E_NOTIMPL
    }
}
#[implement(IDataObject)]
struct Provider {
    offers: Vec<(u16, Data)>,
    counts: Arc<Counts>,
}
impl Provider_Impl {
    fn lookup(&self, p: *const FORMATETC) -> Result<(u16, &Data), HRESULT> {
        // Called by COM through its vtable, with a FORMATETC for this call.
        let requested = unsafe { p.as_ref() }.ok_or(E_INVALIDARG)?;
        let id = requested.cfFormat;
        if requested.tymed != TYMED_HGLOBAL.0 as u32
            || requested.dwAspect != DVASPECT_CONTENT.0
            || requested.lindex != -1
            || !requested.ptd.is_null()
        {
            return Err(DV_E_TYMED);
        }
        let data = &self
            .offers
            .iter()
            .find(|(i, _)| *i == id)
            .ok_or(DV_E_FORMATETC)?
            .1;
        if matches!(data, Data::Incompatible) {
            return Err(DV_E_TYMED);
        }
        Ok((id, data))
    }
}
impl IDataObject_Impl for Provider_Impl {
    fn QueryGetData(&self, p: *const FORMATETC) -> HRESULT {
        if let Some(f) = unsafe { p.as_ref() } {
            self.counts.queries.lock().unwrap().push(f.cfFormat);
        }
        self.lookup(p).map_or_else(|e| e, |_| S_OK)
    }
    fn GetData(&self, p: *const FORMATETC) -> windows::core::Result<STGMEDIUM> {
        if let Some(requested) = unsafe { p.as_ref() } {
            self.counts.gets.lock().unwrap().push(requested.cfFormat);
        }
        let (_, data) = self.lookup(p).map_err(Error::from_hresult)?;
        if matches!(data, Data::Fail) {
            return Err(Error::from_hresult(E_FAIL));
        }
        let mut owner = ReleaseOwner {
            handle: HGLOBAL::default(),
            count: self.counts.released.clone(),
        };
        if !matches!(data, Data::Null | Data::WrongStream) {
            let (bytes, fill) = match data {
                Data::Bytes(bytes) => (bytes.as_slice(), false),
                Data::NoTerminator => (&[0x41u8; 8][..], true),
                _ => return Err(Error::from_hresult(E_FAIL)),
            };
            // Produce fully initialized movable native storage; the release
            // owner already exists if GlobalLock fails after allocation.
            owner.handle = unsafe { GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, bytes.len()) }?;
            let ptr = unsafe { GlobalLock(owner.handle) }.cast::<u8>();
            if ptr.is_null() {
                return Err(Error::from_hresult(E_FAIL));
            }
            // No fallible code between the lock and unlock; write <= GlobalSize.
            unsafe {
                if fill {
                    ptr.write_bytes(0x41, GlobalSize(owner.handle));
                } else {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
                }
                // A zero return is normal when the last lock is released.
                let _ = GlobalUnlock(owner.handle);
            }
        }
        let handle = owner.handle;
        let release: ISequentialStream = owner.into();
        let unk: IUnknown = release.cast()?;
        if matches!(data, Data::WrongStream) {
            // A contract violation with a *valid* medium of a different kind.
            let stream = unsafe { CreateStreamOnHGlobal(HGLOBAL::default(), true) }?;
            return Ok(STGMEDIUM {
                tymed: windows::Win32::System::Com::TYMED_ISTREAM.0 as u32,
                u: STGMEDIUM_0 {
                    pstm: ManuallyDrop::new(Some(stream)),
                },
                pUnkForRelease: ManuallyDrop::new(Some(unk)),
            });
        }
        Ok(STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            u: STGMEDIUM_0 { hGlobal: handle },
            pUnkForRelease: ManuallyDrop::new(Some(unk)),
        })
    }
    fn GetDataHere(&self, _: *const FORMATETC, _: *mut STGMEDIUM) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn GetCanonicalFormatEtc(&self, _: *const FORMATETC, _: *mut FORMATETC) -> HRESULT {
        E_NOTIMPL
    }
    fn SetData(
        &self,
        _: *const FORMATETC,
        _: *const STGMEDIUM,
        _: windows::core::BOOL,
    ) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn EnumFormatEtc(&self, _: u32) -> windows::core::Result<IEnumFORMATETC> {
        Err(E_NOTIMPL.into())
    }
    fn DAdvise(
        &self,
        _: *const FORMATETC,
        _: u32,
        _: Ref<IAdviseSink>,
    ) -> windows::core::Result<u32> {
        Err(E_NOTIMPL.into())
    }
    fn DUnadvise(&self, _: u32) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn EnumDAdvise(&self) -> windows::core::Result<IEnumSTATDATA> {
        Err(E_NOTIMPL.into())
    }
}
fn bytes(s: &str) -> Vec<u8> {
    s.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}
fn object(offers: Vec<(u16, Data)>) -> (IDataObject, Arc<Counts>) {
    let counts = Arc::new(Counts::default());
    (
        Provider {
            offers,
            counts: counts.clone(),
        }
        .into(),
        counts,
    )
}
fn check(counts: &Counts, expected: &[u16], released: usize) {
    assert_eq!(&*counts.gets.lock().unwrap(), expected);
    assert_eq!(counts.released.load(Ordering::SeqCst), released);
}
#[test]
fn copy_requires_valid_current_text_and_an_explicit_client_ack() {
    use gpui::DispatchEventResult as R;
    for valid in [false, true] {
        for current in [false, true] {
            assert!(!accepted(valid, current, None));
            assert!(!accepted(valid, current, Some(R::default())));
            for propagate in [false, true] {
                for default_prevented in [false, true] {
                    assert_eq!(
                        accepted(
                            valid,
                            current,
                            Some(R {
                                propagate,
                                default_prevented
                            })
                        ),
                        valid && current && !propagate && default_prevented
                    );
                }
            }
        }
    }
}

#[test]
fn hover_only_queries_drop_reads_exactly_once_from_the_actual_object() {
    let _ole = Apartment::new();
    let id = url_format().unwrap();
    let (hover, h) = object(vec![(id, Data::Fail), (CF_HDROP.0, Data::Fail)]);
    let g = Gesture::enter(Some(&hover), true);
    assert!(g.accepts_copy());
    assert_eq!(*h.queries.lock().unwrap(), [id]);
    check(&h, &[], 0);
    let literal = "https://example.invalid/á/%2f?b=2&a=1#keep";
    let (actual, a) = object(vec![
        (id, Data::Bytes(bytes(literal))),
        (CF_UNICODETEXT.0, Data::Fail),
    ]);
    assert!(
        matches!(g.finish(Some(&actual), true), Finish::Text(ExternalLinkDrop::Links(lines)) if lines == [literal])
    );
    assert!(a.queries.lock().unwrap().is_empty());
    check(&a, &[id], 1);
}
#[test]
fn missing_or_broken_preferred_data_never_selects_fallback_and_releases_its_medium() {
    let _ole = Apartment::new();
    let id = url_format().unwrap();
    for (data, line, releases) in [
        (Data::WrongStream, None, 1),
        (Data::Null, None, 1),
        (Data::NoTerminator, None, 1),
        (Data::Bytes(vec![0, 0xd8, 0, 0]), None, 1),
        (Data::Bytes(vec![1; MAX_MEDIUM + 2]), None, 1),
        (
            Data::Bytes(bytes("https://example.invalid/\0tail")),
            None,
            1,
        ),
        (Data::Bytes(bytes("file:///private")), Some(1), 1),
        (Data::Fail, None, 0),
    ] {
        let (obj, counts) = object(vec![
            (id, data),
            (
                CF_UNICODETEXT.0,
                Data::Bytes(bytes("https://fallback.invalid/")),
            ),
        ]);
        let g = Gesture::enter(Some(&obj), true);
        assert!(
            matches!(g.finish(Some(&obj),true),Finish::Text(ExternalLinkDrop::Rejected{line:l}) if l==line)
        );
        check(&counts, &[id], releases);
    }
    let (obj, counts) = object(vec![(id, Data::Incompatible), (CF_HDROP.0, Data::Fail)]);
    let g = Gesture::enter(Some(&obj), true);
    assert!(!g.accepts_copy());
    assert!(matches!(
        g.finish(Some(&obj), true),
        Finish::Text(ExternalLinkDrop::Rejected { line: None })
    ));
    assert_eq!(*counts.queries.lock().unwrap(), [id]);
    check(&counts, &[], 0);

    let (hover, _) = object(vec![(id, Data::Fail)]);
    let (different, c) = object(vec![(
        CF_UNICODETEXT.0,
        Data::Bytes(bytes("https://fallback.invalid/")),
    )]);
    let gesture = Gesture::enter(Some(&hover), true);
    assert!(matches!(
        gesture.finish(Some(&different), true),
        Finish::Text(ExternalLinkDrop::Rejected { line: None })
    ));
    assert!(c.queries.lock().unwrap().is_empty());
    check(&c, &[id], 0);
}
#[test]
fn cancelled_unsupported_or_copy_denied_never_materializes_any_text() {
    let _ole = Apartment::new();
    let (obj, c) = object(vec![(CF_UNICODETEXT.0, Data::Fail)]);
    let mut g = Gesture::enter(Some(&obj), true);
    assert!(g.accepts_copy());
    // A Leave removes exactly this state; a subsequent Drop cannot reuse it.
    drop(std::mem::take(&mut g));
    assert!(matches!(g.finish(Some(&obj), true), Finish::None));
    assert!(matches!(
        Gesture::enter(Some(&obj), false).finish(Some(&obj), true),
        Finish::None
    ));
    assert!(matches!(
        Gesture::enter(Some(&obj), true).finish(Some(&obj), false),
        Finish::None
    ));
    check(&c, &[], 0);
    let (empty, c) = object(vec![]);
    assert!(matches!(
        Gesture::enter(Some(&empty), true).finish(Some(&obj), true),
        Finish::None
    ));
    check(&c, &[], 0);
}
fn hdrop(wide: bool, paths: &[&str]) -> Vec<u8> {
    let mut b = vec![0; 20];
    b[0] = 20;
    b[16] = u8::from(wide);
    for path in paths {
        if wide {
            b.extend(bytes(path));
        } else {
            b.extend(path.as_bytes());
            b.push(0);
        }
    }
    b.extend(vec![0; if wide { 2 } else { 1 }]);
    b
}
#[test]
fn ansi_and_wide_files_use_only_hdrop_and_submit_only_the_unchanged_paths() {
    let _ole = Apartment::new();
    for wide in [false, true] {
        let name = if wide {
            r"C:\fixture\á.txt"
        } else {
            r"C:\fixture\one.txt"
        };
        let b = hdrop(wide, &[name, r"C:\fixture\two.txt"]);
        let (obj, c) = object(vec![
            (CF_HDROP.0, Data::Bytes(b.clone())),
            (CF_UNICODETEXT.0, Data::Fail),
        ]);
        let g = Gesture::enter(Some(&obj), true);
        assert!(
            matches!(&g,Gesture::Files(paths) if paths.0.len()==2 && paths.0[0].as_os_str()==std::ffi::OsStr::new(name))
        );
        check(&c, &[CF_HDROP.0], 1);
        assert!(matches!(g.finish(Some(&obj), true), Finish::Files(true)));
        check(&c, &[CF_HDROP.0, CF_HDROP.0], 2);
        let g = Gesture::enter(Some(&obj), true);
        let (changed, k) = object(vec![(
            CF_HDROP.0,
            Data::Bytes(hdrop(wide, &[r"C:\fixture\changed.txt"])),
        )]);
        assert!(matches!(
            g.finish(Some(&changed), true),
            Finish::Files(false)
        ));
        check(&k, &[CF_HDROP.0], 1);
        let g = Gesture::enter(Some(&obj), true);
        assert!(matches!(g.finish(None, true), Finish::Files(false)));
    }
}
#[test]
fn file_list_headers_double_terminators_and_limits_are_checked_before_dispatch() {
    assert!(decode_files(&[0; 19]).is_err());
    let mut b = hdrop(true, &["one"]);
    b[0] = 19;
    assert!(decode_files(&b).is_err());
    let mut b = hdrop(true, &["one"]);
    b[0] = 21;
    assert!(decode_files(&b).is_err());
    let mut b = hdrop(true, &["one"]);
    b.pop();
    assert!(decode_files(&b).is_err());
    for wide in [true, false] {
        assert!(decode_files(&hdrop(wide, &[])).is_err());
        assert!(decode_files(&hdrop(wide, &vec!["test"; MAX_FILES + 1])).is_err());
        assert!(decode_files(&hdrop(wide, &[&"x".repeat(MAX_PATH_UNITS + 1)])).is_err());
        assert!(decode_files(&hdrop(wide, &vec!["test"; MAX_FILES])).is_ok());
    }
    assert!(decode_files(&vec![0; MAX_FILES_BYTES + 1]).is_err());
}
#[test]
fn decoded_utf8_and_row_bounds_are_atomic_and_redacted() {
    let prefix = "https://example.invalid/";
    assert!(
        matches!(decode(Kind::Unicode,&bytes(&[prefix;MAX_ROWS].join("\r\n"))),Ok(lines) if lines.len()==MAX_ROWS)
    );
    assert_eq!(
        decode(Kind::Unicode, &bytes(&[prefix; MAX_ROWS + 1].join("\n"))),
        Err(Failure::Rows)
    );
    assert_eq!(
        decode(Kind::Unicode, &bytes(&"€".repeat(MAX_TEXT / 3 + 1))),
        Err(Failure::TextSize)
    );
    assert_eq!(
        decode(Kind::UrlW(1), &bytes(&[prefix; 2].join("\n"))),
        Err(Failure::Rows)
    );
    let err = decode(
        Kind::Unicode,
        &bytes(&format!("{prefix}\nhttps://secret@host.invalid/")),
    )
    .unwrap_err();
    assert_eq!(err, Failure::Url { line: 2 });
    assert!(!format!("{err:?}").contains("secret"));
}
