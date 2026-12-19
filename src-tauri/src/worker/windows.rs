//! Windows worker transport. The child stays suspended until its token is checked.
use std::ffi::OsStr;
use std::fs::File;
use std::io;
#[cfg(test)]
use std::io::{Read, Write};
use std::mem::{size_of, size_of_val};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::Duration;
#[cfg(test)]
use std::time::Instant;

use uuid::Uuid;
use windows_sys::Win32::{
    Foundation::{LocalFree, SetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT},
    Security::{Isolation::*, *},
    System::{Pipes::*, Threading::*},
};

#[track_caller]
fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        let error = io::Error::last_os_error();
        #[cfg(test)]
        eprintln!("{}: {error}", std::panic::Location::caller());
        Err(error)
    } else {
        Ok(())
    }
}

fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}

struct Profile {
    name: Vec<u16>,
    sid: PSID,
}

impl Profile {
    fn create() -> io::Result<Self> {
        let name = wide(format!("PhotoFinderWorker{}", Uuid::new_v4().simple()));
        let mut sid = null_mut();
        let hr = unsafe {
            CreateAppContainerProfile(
                name.as_ptr(),
                name.as_ptr(),
                name.as_ptr(),
                null(),
                0,
                &mut sid,
            )
        };
        if hr != 0 {
            return Err(io::Error::from_raw_os_error(hr));
        }
        Ok(Self { name, sid })
    }
}

// The SID allocation belongs exclusively to this profile and is immutable until drop.
unsafe impl Send for Profile {}
unsafe impl Sync for Profile {}

impl Drop for Profile {
    fn drop(&mut self) {
        unsafe {
            FreeSid(self.sid);
            DeleteAppContainerProfile(self.name.as_ptr());
        }
    }
}

// Both arrays and every SID returned by DeriveCapabilitySidsFromName use LocalFree.
#[derive(Default)]
struct Sids {
    data: *mut PSID,
    count: u32,
}
impl Drop for Sids {
    fn drop(&mut self) {
        unsafe {
            for i in 0..self.count {
                LocalFree(*self.data.add(i as usize));
            }
            LocalFree(self.data.cast());
        }
    }
}

fn registry_read() -> io::Result<Sids> {
    let mut groups = Sids::default();
    let mut caps = Sids::default();
    unsafe {
        check(DeriveCapabilitySidsFromName(
            wide("registryRead").as_ptr(),
            &mut groups.data,
            &mut groups.count,
            &mut caps.data,
            &mut caps.count,
        ))?;
    }
    if caps.count != 1 || caps.data.is_null() {
        return Err(io::Error::other("registryRead unavailable"));
    }
    Ok(caps)
}

fn pipe(child_reads: bool) -> io::Result<(File, File)> {
    let security = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        bInheritHandle: 1,
        lpSecurityDescriptor: null_mut(),
    };
    let (mut read, mut write) = (null_mut(), null_mut());
    unsafe {
        check(CreatePipe(&mut read, &mut write, &security, 65536))?;
        let read = File::from_raw_handle(read);
        let write = File::from_raw_handle(write);
        let (parent, child) = if child_reads {
            (write, read)
        } else {
            (read, write)
        };
        check(SetHandleInformation(
            parent.as_raw_handle(),
            HANDLE_FLAG_INHERIT,
            0,
        ))?;
        Ok((parent, child))
    }
}

struct Attributes(Vec<usize>);
impl Attributes {
    fn new() -> io::Result<Self> {
        let mut bytes = 0;
        unsafe {
            InitializeProcThreadAttributeList(null_mut(), 3, 0, &mut bytes);
            if bytes == 0 {
                return Err(io::Error::last_os_error());
            }
            let mut list = vec![0usize; bytes.div_ceil(size_of::<usize>())];
            check(InitializeProcThreadAttributeList(
                list.as_mut_ptr().cast(),
                3,
                0,
                &mut bytes,
            ))?;
            Ok(Self(list))
        }
    }
    fn ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.0.as_mut_ptr().cast()
    }

    // Values must stay alive and stationary through CreateProcessW and list destruction.
    unsafe fn add<T>(&mut self, key: u32, value: &T) -> io::Result<()> {
        check(UpdateProcThreadAttribute(
            self.ptr(),
            0,
            key as usize,
            std::ptr::from_ref(value).cast(),
            size_of_val(value),
            null_mut(),
            null(),
        ))
    }
}
impl Drop for Attributes {
    fn drop(&mut self) {
        unsafe {
            DeleteProcThreadAttributeList(self.ptr());
        }
    }
}

// Check the actual access decision. Some Windows versions reject
// TokenIsLessPrivilegedAppContainer with ERROR_INVALID_PARAMETER.
fn package_access(token: HANDLE, group: &str) -> io::Result<bool> {
    let descriptor = wide(format!("O:SYG:SYD:(A;;0x1;;;WD)(A;;0x1;;;{group})"));
    let mut sd = null_mut();
    let mut privileges = PRIVILEGE_SET::default();
    let mut size = size_of_val(&privileges) as u32;
    let mut granted = 0;
    let mut status = 0;
    unsafe {
        check(
            Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW(
                descriptor.as_ptr(),
                1,
                &mut sd,
                null_mut(),
            ),
        )?;
        let result = check(AccessCheck(
            sd,
            token,
            1,
            &GENERIC_MAPPING::default(),
            &mut privileges,
            &mut size,
            &mut granted,
            &mut status,
        ));
        LocalFree(sd);
        result?;
    }
    Ok(status != 0 && granted == 1)
}

fn verify_token(process: HANDLE, expected: PSID) -> io::Result<()> {
    let mut token = null_mut();
    unsafe {
        check(OpenProcessToken(
            process,
            TOKEN_QUERY | TOKEN_DUPLICATE,
            &mut token,
        ))?;
        let token = OwnedHandle::from_raw_handle(token);
        let mut used = 0;
        {
            let mut enabled = 0u32;
            check(GetTokenInformation(
                token.as_raw_handle(),
                TokenIsAppContainer,
                std::ptr::from_mut(&mut enabled).cast(),
                4,
                &mut used,
            ))?;
            if enabled == 0 {
                return Err(io::Error::other("LPAC required"));
            }
        }
        let mut duplicate = null_mut();
        check(DuplicateToken(
            token.as_raw_handle(),
            SecurityIdentification,
            &mut duplicate,
        ))?;
        let duplicate = OwnedHandle::from_raw_handle(duplicate);
        if package_access(duplicate.as_raw_handle(), "S-1-15-2-1")?
            || !package_access(duplicate.as_raw_handle(), "S-1-15-2-2")?
        {
            return Err(io::Error::other("LPAC access policy"));
        }
        let mut info = [0usize; 32];
        check(GetTokenInformation(
            token.as_raw_handle(),
            TokenAppContainerSid,
            info.as_mut_ptr().cast(),
            size_of_val(&info) as u32,
            &mut used,
        ))?;
        let sid = (*info.as_ptr().cast::<TOKEN_APPCONTAINER_INFORMATION>()).TokenAppContainer;
        if sid.is_null() || EqualSid(sid, expected) == 0 {
            return Err(io::Error::other("unexpected profile"));
        }
    }
    Ok(())
}

pub(super) mod exiftool;

struct Process {
    handle: OwnedHandle,
    _profile: Profile,
    _job: Option<OwnedHandle>,
}

pub(super) struct Child {
    process: Process,
    input: File,
    output: File,
    _diagnostics: File,
}

impl Drop for Process {
    fn drop(&mut self) {
        unsafe {
            TerminateProcess(self.handle.as_raw_handle(), 1);
            WaitForSingleObject(self.handle.as_raw_handle(), 5000);
        }
    }
}

const WORKER: &str = r#"-I -B -S -u -c "import sys,runpy;sys.path.insert(0,'worker');runpy.run_module('core',run_name='__main__')" --stdio"#;

fn launch(root: &Path, args: &str) -> io::Result<Child> {
    launch_program(root, Runtime::Python, args)
}

enum Runtime {
    Python,
    ExifTool,
}

fn launch_program(root: &Path, runtime: Runtime, args: &str) -> io::Result<Child> {
    let relative_exe = match runtime {
        Runtime::Python => "python.exe",
        Runtime::ExifTool => r"strawberry\perl\bin\perl.exe",
    };
    let program = root.join(relative_exe);
    if !root.is_absolute()
        || !program.is_file()
        || root.symlink_metadata()?.file_type().is_symlink()
    {
        return Err(io::Error::other("missing runtime"));
    }
    let exe = wide(&program);
    let cwd = wide(root);
    let mut cmd = wide(format!("{relative_exe} {args}"));
    let mut env = Vec::new();
    for key in [
        "LOCALAPPDATA",
        "SystemDrive",
        "SystemRoot",
        "USERPROFILE",
        "windir",
    ] {
        let value = std::env::var_os(key).ok_or_else(|| io::Error::other("Windows environment"))?;
        env.extend(format!("{key}=").encode_utf16());
        env.extend(wide(value));
    }
    env.push(0);
    let (input, stdin) = pipe(true)?;
    let (output, stdout) = pipe(false)?;
    let (diagnostics, stderr) = pipe(false)?;
    let handles = [
        stdin.as_raw_handle(),
        stdout.as_raw_handle(),
        stderr.as_raw_handle(),
    ];
    let profile = Profile::create()?;
    let caps = registry_read()?;
    let mut registry = SID_AND_ATTRIBUTES {
        Sid: unsafe { *caps.data },
        Attributes: 4,
    };
    let security = SECURITY_CAPABILITIES {
        AppContainerSid: profile.sid,
        Capabilities: &mut registry,
        CapabilityCount: 1,
        Reserved: 0,
    };
    let opt_out = 1u32;
    let mut attrs = Attributes::new()?;
    unsafe {
        attrs.add(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, &security)?;
        attrs.add(
            PROC_THREAD_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY,
            &opt_out,
        )?;
        attrs.add(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &handles)?;
        let startup = STARTUPINFOEXW {
            StartupInfo: STARTUPINFOW {
                cb: size_of::<STARTUPINFOEXW>() as u32,
                dwFlags: STARTF_USESTDHANDLES,
                hStdInput: handles[0],
                hStdOutput: handles[1],
                hStdError: handles[2],
                ..Default::default()
            },
            lpAttributeList: attrs.ptr(),
        };
        let mut pi = PROCESS_INFORMATION::default();
        check(CreateProcessW(
            exe.as_ptr(),
            cmd.as_mut_ptr(),
            null(),
            null(),
            1,
            CREATE_SUSPENDED
                | CREATE_NO_WINDOW
                | CREATE_UNICODE_ENVIRONMENT
                | EXTENDED_STARTUPINFO_PRESENT,
            env.as_ptr().cast(),
            cwd.as_ptr(),
            &startup.StartupInfo,
            &mut pi,
        ))?;
        drop(attrs);
        let thread = OwnedHandle::from_raw_handle(pi.hThread);
        let mut session = Child {
            process: Process {
                handle: OwnedHandle::from_raw_handle(pi.hProcess),
                _profile: profile,
                _job: None,
            },
            input,
            output,
            _diagnostics: diagnostics,
        };
        verify_token(pi.hProcess, session.process._profile.sid)?;
        if let Runtime::ExifTool = runtime {
            session.process._job = Some(exiftool::limit_process(pi.hProcess)?);
        }
        if ResumeThread(thread.as_raw_handle()) != 1 {
            return Err(io::Error::other("resume failed"));
        }
        Ok(session)
    }
}

#[cfg(test)]
impl Child {
    // Only fixed, small startup requests are sent here. Never wait indefinitely for a reply.
    fn request(&mut self, request: &str) -> io::Result<Vec<u8>> {
        writeln!(self.input, "{request}")?;
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut reply = Vec::new();
        let mut chunk = [0u8; 4096];
        while Instant::now() < deadline {
            let mut available = 0;
            unsafe {
                check(PeekNamedPipe(
                    self.output.as_raw_handle(),
                    null_mut(),
                    0,
                    null_mut(),
                    &mut available,
                    null_mut(),
                ))?;
            }
            if available == 0 {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            }
            let count = chunk.len().min(available as usize);
            self.output.read_exact(&mut chunk[..count])?;
            reply.extend_from_slice(&chunk[..count]);
            if reply.len() > 65536 {
                return Err(io::Error::other("oversize frame"));
            }
            if reply.ends_with(b"\n") {
                return Ok(reply);
            }
        }
        Err(io::ErrorKind::TimedOut.into())
    }
}

pub(super) fn start(root: &Path) -> Result<super::WorkerSession, crate::PublicError> {
    start_stdio(root, WORKER)
}

pub(super) fn start_objects(
    root: &Path,
    tokens: &[Uuid],
) -> Result<super::WorkerSession, crate::PublicError> {
    let mut args = format!("{WORKER} --rt-detr");
    for token in tokens {
        args.push(' ');
        args.push_str(&token.to_string());
    }
    start_stdio(root, &args)
}

fn start_stdio(root: &Path, args: &str) -> Result<super::WorkerSession, crate::PublicError> {
    let child =
        launch(root, args).map_err(|_| crate::PublicError::from_code("UNSAFE_DESTINATION"))?;
    connect(child).map_err(|e| {
        crate::PublicError::from_code(match e {
            super::WorkerError::VersionMismatch => "VERSION_MISMATCH",
            super::WorkerError::Remote(ref err) => &err.code,
            _ => "INTERNAL_ERROR",
        })
    })
}

fn connect(child: Child) -> Result<super::WorkerSession, super::WorkerError> {
    connect_with_preview(child, Vec::new(), Duration::from_secs(15))
}

pub(super) fn start_preview(
    runtime: &Path,
    mode: &str,
    token: Uuid,
    preview: Vec<u8>,
) -> Result<super::WorkerSession, crate::PublicError> {
    start_preview_with_prelude(runtime, mode, token, preview, &[])
}

pub(super) fn start_preview_with_prelude(
    runtime: &Path,
    mode: &str,
    token: Uuid,
    mut preview: Vec<u8>,
    prelude: &[u8],
) -> Result<super::WorkerSession, crate::PublicError> {
    let args = format!("{WORKER} {mode} {token} {}", preview.len());
    preview.extend_from_slice(prelude);
    let child =
        launch(runtime, &args).map_err(|_| crate::PublicError::from_code("UNSAFE_DESTINATION"))?;
    connect_with_preview(child, preview, Duration::from_secs(15))
        .map_err(super::preview_worker_error)
}

fn connect_with_preview(
    child: Child,
    preview: Vec<u8>,
    timeout: Duration,
) -> Result<super::WorkerSession, super::WorkerError> {
    let started = std::time::Instant::now();
    let setup = || -> io::Result<_> {
        let mut diagnostics = child._diagnostics.try_clone()?;
        std::thread::Builder::new()
            .name("worker-stderr".into())
            .spawn(move || {
                // Diagnostics may contain untrusted text. Drain without logging.
                let _ = io::copy(&mut diagnostics, &mut io::sink());
            })?;
        super::transport::Transport::open(
            child.input.try_clone()?,
            child.output.try_clone()?,
            preview,
        )
    };
    let transport = setup().map_err(|_| super::WorkerError::Closed)?;
    let capabilities = transport.negotiate(timeout.saturating_sub(started.elapsed()))?;
    Ok(super::WorkerSession {
        _child: child,
        transport,
        capabilities,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// The qualification recipe stages a reviewed evaluation script, verified
    /// model weights and isolated samples next to this copy of the test binary.
    #[test]
    #[ignore = "requires an isolated evaluation runtime"]
    fn confined_model_evaluation() {
        let exe = std::env::current_exe().unwrap();
        let root = exe.parent().unwrap().join("worker-runtime");
        let child = launch(&root, "-I -B -u evaluation.py").expect("LPAC evaluation");
        let output = child.output.try_clone().unwrap();
        let mut diagnostics = child._diagnostics.try_clone().unwrap();
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = io::copy(&mut diagnostics, &mut io::sink());
        });
        std::thread::spawn(move || {
            let mut report = Vec::new();
            let read = output.take(65537).read_to_end(&mut report);
            let _ = sender.send(read.map(|_| report));
        });
        let report = receiver
            .recv_timeout(Duration::from_secs(240))
            .expect("evaluation deadline")
            .expect("read evaluation report");
        assert!(report.len() <= 65536, "oversize evaluation report");
        let report: serde_json::Value = serde_json::from_slice(&report).expect("JSON report");
        println!("{report}");
        assert_eq!(report["ok"], true);
    }

    #[test]
    #[ignore = "requires the isolated OBJ-001-D runtime"]
    fn confined_detector_batch() {
        use super::super::{InferenceBatch, InferenceInput, InferenceItem};

        let exe = std::env::current_exe().unwrap();
        let runtime = exe.parent().unwrap().join("worker-runtime");
        let child = launch(&runtime, "-I -B -S -u transport_probe.py").expect("LPAC detector");
        let session = connect(child).expect("detector handshake");
        let caps = session.capabilities();
        let revision = "b5266597ef253407995497df94da34f244bbec05";
        assert_eq!(caps.models.len(), 1);
        assert_eq!(caps.models[0].model, "rt-detr-r50vd");
        assert_eq!(caps.models[0].model_version, revision);
        assert_eq!(caps.devices, ["DmlExecutionProvider"]);
        let views = [
            "bus",
            "masked-bus",
            "unknown",
            "brick",
            "zidane",
            "masked-zidane",
            "flower",
            "grace_hopper",
            "masked-grace_hopper",
        ];
        let items: Vec<_> = views
            .iter()
            .map(|view| InferenceItem {
                item_id: view,
                input: InferenceInput::InputRef(view),
            })
            .collect();
        let batch = InferenceBatch {
            model: "rt-detr-r50vd",
            model_version: revision,
            items: &items,
        };
        let mut results = session
            .infer(&batch, None, Duration::from_secs(60))
            .unwrap()
            .wait()
            .unwrap();
        let error = results.remove("unknown").unwrap().unwrap_err();
        assert_eq!(error.code, "INVALID_REQUEST");
        let mut images = serde_json::Map::new();
        for (view, item) in results {
            images.insert(view, serde_json::Value::Object(item.unwrap()));
        }
        let report = serde_json::json!({
            "model": batch.model, "revision": revision, "device": caps.devices[0],
            "unknown": error.code, "images": images,
        });
        println!("OBJ-001-D {report}");
    }

    fn prepare_detector_input(name: &str) -> (String, String, String) {
        use photo_finder_indexer::decode::{render_original, DisplaySize};
        use photo_finder_indexer::{fingerprint_original, PhotoFormat};
        use source_access::{create_output, open_original, RootRegistry, SourceRef};

        let exe = std::env::current_exe().unwrap();
        let base = exe.parent().unwrap();
        let runtime = base.join("worker-runtime");
        let inputs = runtime.join("prepared");
        let source = base.join("source");
        let registry = RootRegistry::new(&[&runtime], &[&source]).unwrap();
        registry.ensure_application_directory(&inputs).unwrap();
        let destination = registry.writable_root(&inputs).unwrap();
        let photo = SourceRef::from_path(source.join(name)).unwrap();
        let (_, metadata) = open_original(&photo).unwrap();
        let fingerprint =
            fingerprint_original(&photo, metadata.len(), metadata.modified().unwrap()).unwrap();
        let jpeg =
            render_original(&photo, PhotoFormat::Jpeg, fingerprint, DisplaySize::Preview).unwrap();
        let token = Uuid::new_v4().to_string();
        let mut file = create_output(&destination, &format!("{token}.jpg")).unwrap();
        file.write_all(&jpeg).unwrap();
        file.sync_all().unwrap();

        (
            token,
            blake3::Hash::from(fingerprint.blake3).to_hex().to_string(),
            blake3::hash(&jpeg).to_hex().to_string(),
        )
    }

    #[test]
    #[ignore = "requires the isolated OBJ-001-G runtime and bus fixture"]
    fn confined_prepared_detector() {
        use super::super::{InferenceBatch, InferenceInput, InferenceItem};
        let exe = std::env::current_exe().unwrap();
        let runtime = exe.parent().unwrap().join("worker-runtime");
        let (token, _, preview_hash) = prepare_detector_input("bus.jpg");

        let child = launch(&runtime, &format!("{WORKER} --qualify-rt-detr {token}")).unwrap();
        let session = connect(child).expect("prepared detector handshake");
        let caps = session.capabilities();
        assert_eq!(caps.devices, ["DmlExecutionProvider"]);
        assert_eq!(caps.models.len(), 1);
        let model = &caps.models[0];
        assert_eq!(model.model, "rt-detr-r50vd");
        assert_eq!(
            model.model_version,
            "b5266597ef253407995497df94da34f244bbec05"
        );
        let items = [
            InferenceItem {
                item_id: "missing",
                input: InferenceInput::InputRef("unknown"),
            },
            InferenceItem {
                item_id: "bus",
                input: InferenceInput::InputRef(&token),
            },
        ];
        let batch = InferenceBatch {
            model: &model.model,
            model_version: &model.model_version,
            items: &items,
        };
        let mut results = session
            .infer(&batch, None, Duration::from_secs(60))
            .unwrap()
            .wait()
            .unwrap();
        assert_eq!(results.len(), 2);
        let error = results.remove("missing").unwrap().unwrap_err();
        assert_eq!(error.code, "INVALID_REQUEST");
        let output = results.remove("bus").unwrap().unwrap();
        let regions = output["detections"].as_array().unwrap();
        assert!(regions
            .iter()
            .any(|r| r["class_id"] == 5 && r["class"] == "bus"));
        println!(
            "OBJ-001-G {}",
            serde_json::json!({
                "detections": regions, "unknown": error.code, "provider": caps.devices[0],
                "revision": model.model_version, "preview_blake3": preview_hash,
            })
        );
    }

    #[test]
    #[ignore = "requires an isolated RT-DETR deployment with the OBJ-001-H fixtures"]
    fn confined_oriented_detector_batch() {
        let report = prepared_detector_batch(["oriented", "blank"]);
        assert_eq!(
            report["views"]["blank"]["detections"],
            serde_json::json!([])
        );
        let regions = report["views"]["oriented"]["detections"]
            .as_array()
            .unwrap();
        assert_eq!(regions.len(), 5);
        assert_eq!(regions.iter().filter(|r| r["class_id"] == 5).count(), 1);
        assert_eq!(regions.iter().filter(|r| r["class_id"] == 0).count(), 4);
        println!("OBJ-001-H {report}");
    }

    #[test]
    #[ignore = "requires the isolated OBJ-001-K airplane fixtures and DirectML runtime"]
    fn confined_airplane_detector_batch() {
        let report = prepared_detector_batch(["airplane", "masked-airplane"]);
        println!("OBJ-001-K {report}");
    }

    #[test]
    #[ignore = "requires the isolated OBJ-001-M formation fixtures and DirectML runtime"]
    fn confined_formation_detector_batch() {
        let formation = prepared_detector_batch(["formation", "masked-lower"]);
        let sky = prepared_detector_batch(["empty-sky"]);
        println!("OBJ-001-M {}", serde_json::json!([formation, sky]));
    }

    fn prepared_detector_batch<const N: usize>(names: [&str; N]) -> serde_json::Value {
        use super::super::{photo_batches, AnalysisSpec, PhotoInput, PhotoRevision};

        let exe = std::env::current_exe().unwrap();
        let runtime = exe.parent().unwrap().join("worker-runtime");
        let inputs = names.map(|name| prepare_detector_input(&format!("{name}.jpg")));
        let hashes: std::collections::HashSet<_> = inputs.iter().map(|(_, hash, _)| hash).collect();
        assert_eq!(hashes.len(), N);
        let tokens: Vec<_> = inputs.iter().map(|(token, _, _)| token.as_str()).collect();
        let child = launch(
            &runtime,
            &format!("{WORKER} --qualify-rt-detr {}", tokens.join(" ")),
        )
        .unwrap();
        let session = connect(child).expect("prepared batch handshake");
        let caps = session.capabilities();
        assert_eq!(caps.devices, ["DmlExecutionProvider"]);
        let spec = AnalysisSpec {
            kind: "objects",
            model: "rt-detr-r50vd",
            model_version: "b5266597ef253407995497df94da34f244bbec05",
            vector_dimension: None,
        };
        let photos: Vec<_> = names
            .into_iter()
            .zip(&inputs)
            .rev()
            .map(|(name, (token, hash, _))| PhotoInput {
                revision: PhotoRevision {
                    photo_id: name,
                    file_id: name,
                    file_revision: 1,
                    content_id: hash,
                },
                input_ref: token,
            })
            .collect();
        let mut batches = photo_batches(&photos, spec, N.try_into().unwrap()).unwrap();
        let batch = batches.next().unwrap();
        assert!(batches.next().is_none());
        let results = session
            .infer_photo_batch(batch, Duration::from_secs(60))
            .unwrap();
        assert_eq!(results.len(), photos.len());
        let mut views = serde_json::Map::new();
        for ((result, photo), preview) in results
            .into_iter()
            .zip(&photos)
            .zip(inputs.iter().rev().map(|(_, _, preview)| preview))
        {
            assert_eq!(result.revision, photo.revision);
            assert_eq!(result.analysis, spec);
            let output = result.output.unwrap();
            let regions = output["detections"].as_array().unwrap();
            views.insert(
                result.revision.photo_id.into(),
                serde_json::json!({
                    "content_blake3": result.revision.content_id, "preview_blake3": preview,
                    "detections": regions,
                }),
            );
        }
        serde_json::json!({
            "views": views, "model": spec.model, "revision": spec.model_version, "provider": caps.devices[0]
        })
    }

    include!("detector_revision_test.rs");
    include!("vector_revision_test.rs");
    include!("scheduled_batch_test.rs");

    #[test]
    #[ignore = "run tests/qualify-worker.ps1 to prepare an isolated deployment"]
    fn confined_transport() {
        let home = std::env::current_exe().unwrap();
        let base = home.parent().unwrap();
        let runtime = base.join("worker-runtime");
        let fixture = base.join("source").join("fixture.bin");
        let before = fs::read(&fixture).unwrap();
        let modified = fixture.metadata().unwrap().modified().unwrap();
        let mut session = launch(&runtime, WORKER).expect("LPAC launch");
        for (request, code) in [
            (
                r#"{"id":"r7","version":2,"method":"hello","params":{}}"#,
                "VERSION_MISMATCH",
            ),
            (
                r#"{"id":"r9","version":1,"method":"hello","params":{"unexpected":true}}"#,
                "INVALID_REQUEST",
            ),
        ] {
            let frame = session.request(request).unwrap();
            let reply: serde_json::Value = serde_json::from_slice(&frame).unwrap();
            assert_eq!(reply["error"]["code"], code);
            assert_eq!(
                reply["id"],
                serde_json::from_str::<serde_json::Value>(request).unwrap()["id"]
            );
        }
        drop(session);
        let production = crate::start_worker().ok().expect("production negotiation");
        assert_eq!(production.capabilities().versions, vec![1]);
        drop(production);

        use super::super::{InferenceBatch, InferenceInput, InferenceItem};
        let child = launch(&runtime, "-I -B -S -u inference_probe.py").unwrap();
        let inference = connect(child).expect("synthetic backend negotiation");
        assert_eq!(inference.capabilities().models[0].model, "synthetic");
        let submit = |item_id, reference| {
            let items = [InferenceItem {
                item_id,
                input: InferenceInput::InputRef(reference),
            }];
            inference
                .infer(
                    &InferenceBatch {
                        model: "synthetic",
                        model_version: "v1",
                        items: &items,
                    },
                    Some(2),
                    Duration::from_secs(5),
                )
                .unwrap()
        };
        let a = submit("left", "tmp9");
        let b = submit("right", "tmp77");
        assert_ne!(a.id(), b.id());
        assert_eq!(
            b.wait().unwrap()["right"].as_ref().unwrap()["vector"],
            serde_json::json!([1, 5])
        );
        assert_eq!(
            a.wait().unwrap()["left"].as_ref().unwrap()["vector"],
            serde_json::json!([1, 4])
        );
        use super::super::{photo_batches, AnalysisSpec, PhotoInput, PhotoRevision, WorkerError};
        let spec = AnalysisSpec {
            kind: "embedding",
            model: "synthetic",
            model_version: "v1",
            vector_dimension: Some(2),
        };
        let photos: Vec<_> = ["tmp1", "unreadable", "badvector", "tmp77", "end"]
            .into_iter()
            .enumerate()
            .map(|(i, input_ref)| PhotoInput {
                revision: PhotoRevision {
                    photo_id: "local-photo",
                    file_id: "local-file",
                    content_id: input_ref,
                    file_revision: i as i64 + 1,
                },
                input_ref,
            })
            .collect();
        let mut results = Vec::new();
        for batch in photo_batches(&photos, spec, std::num::NonZeroUsize::new(2).unwrap()).unwrap()
        {
            results.extend(
                inference
                    .infer_photo_batch(batch, Duration::from_secs(5))
                    .unwrap(),
            );
        }
        assert_eq!(results.len(), photos.len());
        for (out, photo) in results.iter().zip(&photos) {
            assert_eq!(out.revision, photo.revision);
            assert_eq!(out.analysis, spec);
        }
        assert_eq!(
            results[0].output.as_ref().unwrap()["vector"],
            serde_json::json!([2, 4])
        );
        assert!(
            matches!(&results[1].output, Err(WorkerError::Remote(err)) if err.code == "INVALID_REQUEST")
        );
        assert_eq!(
            results[3].output.as_ref().unwrap()["vector"],
            serde_json::json!([2, 5])
        );
        assert_eq!(results[2].output, Err(WorkerError::InvalidReply));
        assert_eq!(
            results[4].output.as_ref().unwrap()["vector"],
            serde_json::json!([1, 3])
        );
        super::super::scheduler::tests::confined_order(inference, photos[0], spec);
        let mut probe = launch(&runtime, r#"-I -B -S -u security_probe.py"#).unwrap();
        let frame = probe.request("synthetic:6006").unwrap();
        assert_eq!(frame, b"6006:synthetic:denied\n");
        drop(probe);
        assert_eq!(fs::read(&fixture).unwrap(), before);
        assert_eq!(fixture.metadata().unwrap().modified().unwrap(), modified);
    }
}
