//! Een stil hulpproces met een eigen, gesloten Windows-procesboom.
use crate::i18n::{Language, language, tr};
use std::{
    io::Read,
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::Path,
    process::{Child, Command, Stdio},
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE},
    System::{Diagnostics::ToolHelp::*, JobObjects::*, Threading::*},
};
pub enum Timeout {
    Fixed(u64),
    Idle(u64),
}
#[derive(Debug)]
pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}
struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
fn job_error() -> &'static str {
    tr(
        "Windows could not isolate the tool safely. Try again.",
        "Windows kon het hulpprogramma niet veilig isoleren. Probeer opnieuw.",
    )
}
impl Handle {
    fn job() -> Result<Self, String> {
        unsafe {
            let job = CreateJobObjectW(null_mut(), std::ptr::null());
            if job.is_null() {
                return Err(job_error().into());
            }
            let job = Handle(job);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of_val(&limits) as u32,
            ) == 0
            {
                return Err(job_error().into());
            }
            Ok(job)
        }
    }
    fn attach(&self, child: &Child) -> bool {
        // De primaire thread is nog geschorst. Een vroege spawn kan dus niet ontsnappen.
        unsafe {
            if AssignProcessToJobObject(self.0, child.as_raw_handle()) == 0 {
                return false;
            }
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
            if snap == INVALID_HANDLE_VALUE {
                return false;
            }
            let snap = Handle(snap);
            let mut entry = THREADENTRY32 {
                dwSize: size_of::<THREADENTRY32>() as u32,
                ..Default::default()
            };
            let mut valid = Thread32First(snap.0, &mut entry);
            while valid != 0 {
                if entry.th32OwnerProcessID == child.id() {
                    let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                    if thread.is_null() {
                        return false;
                    }
                    let thread = Handle(thread);
                    return ResumeThread(thread.0) == 1;
                }
                valid = Thread32Next(snap.0, &mut entry);
            }
            false
        }
    }
    fn finish(&self) {
        unsafe {
            TerminateJobObject(self.0, 1);
            let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
            for _ in 0..500 {
                if QueryInformationJobObject(
                    self.0,
                    JobObjectBasicAccountingInformation,
                    (&raw mut info).cast(),
                    size_of_val(&info) as u32,
                    null_mut(),
                ) == 0
                    || info.ActiveProcesses == 0
                {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
}
const CAP: usize = 16 * 1024 * 1024;
fn read_stream(
    mut input: impl Read,
    tx: Option<mpsc::SyncSender<String>>,
    clock: Instant,
    last: &AtomicU64,
) -> String {
    let mut buffer = [0; 8192];
    let mut data = Vec::new();
    let mut part = Vec::new();
    let limit = if tx.is_some() { CAP } else { 65536 };
    while let Ok(n) = input.read(&mut buffer) {
        if n == 0 {
            break;
        }
        if let Some(tx) = &tx {
            last.store(clock.elapsed().as_millis() as u64, Ordering::Relaxed);
            for &b in &buffer[..n] {
                if b == b'\n' {
                    if part.len() < 65536 {
                        let _ = tx.try_send(
                            String::from_utf8_lossy(&part)
                                .trim_end_matches('\r')
                                .to_owned(),
                        );
                    }
                    part.clear();
                } else if part.len() < 65536 {
                    part.push(b)
                }
            }
        }
        let count = n.min(limit - data.len());
        data.extend_from_slice(&buffer[..count]);
    }
    if let Some(tx) = tx
        && !part.is_empty()
        && part.len() < 65536
    {
        let _ = tx.try_send(String::from_utf8_lossy(&part).into_owned());
    }
    String::from_utf8_lossy(&data).into_owned()
}
pub fn run(
    exe: &Path,
    args: &[String],
    cwd: &Path,
    stop: &AtomicBool,
    timeout: Timeout,
    line: &mut dyn FnMut(&str),
) -> Result<Output, String> {
    if stop.load(Ordering::Acquire) {
        return Err(tr("Cancelled", "Geannuleerd").into());
    }
    if !exe.is_absolute()
        || !cwd.is_absolute()
        || !exe.is_file()
        || exe
            .extension()
            .is_none_or(|x| !x.eq_ignore_ascii_case("exe"))
    {
        return Err(tr(
            "A tool is missing. Reinstall VideoHaler.",
            "Hulpprogramma ontbreekt. Installeer VideoHaler opnieuw.",
        )
        .into());
    }
    let job = Handle::job()?;
    let system = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .ok_or_else(job_error)?;
    let mut cmd = Command::new(exe);
    cmd.env_clear();
    for var in [
        "SystemRoot",
        "WINDIR",
        "USERPROFILE",
        "LOCALAPPDATA",
        "APPDATA",
        "TEMP",
        "TMP",
        "PROGRAMDATA",
        "SYSTEMDRIVE",
        "NUMBER_OF_PROCESSORS",
        "PROCESSOR_ARCHITECTURE",
        "OS",
    ] {
        if let Some(v) = std::env::var_os(var) {
            cmd.env(var, v);
        }
    }
    cmd.env("PATH", system.join("System32"))
        .env("NoDefaultCurrentDirectoryInExePath", "1")
        .env("DENO_NO_UPDATE_CHECK", "1")
        .env("DENO_NO_PROMPT", "1")
        .env("DENO_NO_PACKAGE_JSON", "1")
        .env("PYTHONUTF8", "1")
        .env("PYTHONIOENCODING", "utf-8")
        .env("NO_COLOR", "1");
    let mut child = cmd
        .args(args)
        .current_dir(cwd)
        .creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            let code = e.raw_os_error().unwrap_or(0);
            match language() {
                Language::English => format!(
                    "The tool could not start (Windows {code}). Choose Settings → Maintenance → Repair tools…"
                ),
                Language::Dutch => format!(
                    "Hulpprogramma start niet (Windows {code}). Kies Instellingen → Onderhoud → Hulpmiddelen herstellen…"
                ),
            }
        })?;
    if !job.attach(&child) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(job_error().into());
    }
    let (tx, rx) = mpsc::sync_channel(128);
    let start = Instant::now();
    let last = AtomicU64::new(0);
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    thread::scope(|s| {
        let stdout = s.spawn(|| read_stream(out, Some(tx), start, &last));
        let stderr = s.spawn(|| read_stream(err, None, start, &last));
        let result = loop {
            for msg in rx.try_iter().take(128) {
                line(&msg)
            }
            if stop.load(Ordering::Acquire) {
                break Err(tr("Cancelled", "Geannuleerd").to_owned());
            }
            let elapsed = start.elapsed();
            let timeout_passed = match timeout {
                Timeout::Fixed(sec) => elapsed >= Duration::from_secs(sec),
                Timeout::Idle(sec) => {
                    elapsed.saturating_sub(Duration::from_millis(last.load(Ordering::Relaxed)))
                        >= Duration::from_secs(sec)
                }
            };
            if timeout_passed {
                break Err(tr(
                    "Timeout. The tool took too long to respond. Try again.",
                    "Time-out. Het hulpprogramma reageerde te lang niet. Probeer opnieuw.",
                )
                .to_owned());
            }
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status.success()),
                Ok(None) => thread::sleep(Duration::from_millis(25)),
                Err(_) => break Err(job_error().to_owned()),
            }
        };
        job.finish();
        let _ = child.wait();
        let output = stdout.join().map_err(|_| job_error())?;
        let errors = stderr.join().map_err(|_| job_error())?;
        for msg in rx.try_iter() {
            line(&msg)
        }
        Ok(Output {
            success: result?,
            stdout: output,
            stderr: errors,
        })
    })
}
