//! A daemon owns one private accounting job. Windows includes every live
//! and retired descendant in its cumulative CPU time, including short runs
//! entirely between samples. The daemon itself never joins this job.
use super::owned;
use liquid_protocol::automation::LocalStats;
use std::{
    mem::{size_of, size_of_val},
    os::windows::io::{AsRawHandle, OwnedHandle},
    ptr::{null, null_mut},
    sync::OnceLock,
};
use windows_sys::Win32::{
    Foundation::{FILETIME, HANDLE},
    System::{
        JobObjects::{
            CreateJobObjectW, IsProcessInJob, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
            JOBOBJECT_BASIC_PROCESS_ID_LIST, JobObjectBasicAccountingInformation,
            JobObjectBasicProcessIdList, QueryInformationJobObject,
        },
        ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        Threading::{
            GetCurrentProcess, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        },
    },
};

const TICKS_PER_MS: u64 = 10_000;
const MAX_MEMBERS: usize = 512;

fn private_job() -> Option<OwnedHandle> {
    // SAFETY: null attributes and name create an unnamed non-inheritable job.
    owned(unsafe { CreateJobObjectW(null(), null()) }).ok()
}

pub(super) fn session() -> Option<&'static OwnedHandle> {
    // Owned for the life of this daemon. If creation is unavailable, leave the
    // metrics unknown and retain the supervisor's separate mandatory job.
    static JOB: OnceLock<Option<OwnedHandle>> = OnceLock::new();
    JOB.get_or_init(private_job).as_ref()
}

pub(super) fn contains(job: &OwnedHandle, process: &OwnedHandle) -> bool {
    let mut member = 0;
    // SAFETY: both handles remain live and the output is a writable BOOL.
    let ok = unsafe { IsProcessInJob(process.as_raw_handle(), job.as_raw_handle(), &mut member) };
    ok != 0 && member != 0
}

fn process_cpu_ms(process: HANDLE) -> Option<u64> {
    let [mut start, mut exit, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: caller holds a live query handle, all four outputs are distinct.
    if unsafe { GetProcessTimes(process, &mut start, &mut exit, &mut kernel, &mut user) } == 0 {
        return None;
    }
    let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    Some(ticks(kernel).saturating_add(ticks(user)) / TICKS_PER_MS)
}

fn working_set(process: HANDLE) -> Option<u64> {
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let mut data = PROCESS_MEMORY_COUNTERS {
        cb: size,
        ..Default::default()
    };
    // SAFETY: the caller holds a live query handle and the size matches data.
    let ok = unsafe { K32GetProcessMemoryInfo(process, &mut data, size) };
    (ok != 0).then_some(data.WorkingSetSize as u64)
}

pub(super) fn member_handle(job: &OwnedHandle, pid: u32) -> Option<OwnedHandle> {
    // SAFETY: limited, non-inheritable query access only. A PID may have
    // been reused since the snapshot. Revalidate the opened object before
    // sampling it and discard an incomplete observation on any race.
    let process = owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) }).ok()?;
    contains(job, &process).then_some(process)
}

fn resident_members(job: &OwnedHandle, active: u32) -> Option<u64> {
    if active == 0 {
        return Some(0);
    }
    if active as usize > MAX_MEMBERS {
        return None;
    }
    // The SDK declares a one-element trailing array. Extend its allocation
    // without ever indexing beyond that Rust array or scanning system PIDs.
    #[repr(C)]
    struct Members {
        header: JOBOBJECT_BASIC_PROCESS_ID_LIST,
        tail: [usize; MAX_MEMBERS - 1],
    }
    let mut ids = Members {
        header: Default::default(),
        tail: [0; MAX_MEMBERS - 1],
    };
    // SAFETY: the buffer has the SDK layout and capacity for MAX_MEMBERS IDs.
    let ok = unsafe {
        QueryInformationJobObject(
            job.as_raw_handle(),
            JobObjectBasicProcessIdList,
            std::ptr::from_mut(&mut ids).cast(),
            size_of_val(&ids) as u32,
            null_mut(),
        )
    };
    if ok == 0
        || ids.header.NumberOfAssignedProcesses != active
        || ids.header.NumberOfProcessIdsInList != active
    {
        return None;
    }
    let mut rss = 0u64;
    for &pid in ids
        .header
        .ProcessIdList
        .iter()
        .chain(&ids.tail)
        .take(active as usize)
    {
        let pid = u32::try_from(pid).ok()?;
        let process = member_handle(job, pid)?;
        rss = rss.checked_add(working_set(process.as_raw_handle())?)?;
    }
    Some(rss)
}

fn helpers(job: &OwnedHandle, stats: &mut LocalStats) {
    let mut totals = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
    // SAFETY: a live job and a writable buffer of the documented size.
    if unsafe {
        QueryInformationJobObject(
            job.as_raw_handle(),
            JobObjectBasicAccountingInformation,
            std::ptr::from_mut(&mut totals).cast(),
            size_of_val(&totals) as u32,
            null_mut(),
        )
    } == 0
    {
        return;
    }
    stats.helper_cpu_ms = totals
        .TotalKernelTime
        .checked_add(totals.TotalUserTime)
        .and_then(|v| u64::try_from(v).ok())
        .map(|ticks| ticks / TICKS_PER_MS);
    stats.helper_count = Some(totals.ActiveProcesses);
    stats.helper_rss_bytes = resident_members(job, totals.ActiveProcesses);
}

pub(crate) fn processes(stats: &mut LocalStats) {
    // SAFETY: this pseudo-handle remains valid throughout the caller's process.
    let process = unsafe { GetCurrentProcess() };
    stats.daemon_cpu_ms = process_cpu_ms(process);
    stats.daemon_rss_bytes = working_set(process);
    stats.helper_cpu_ms = None;
    stats.helper_count = None;
    stats.helper_rss_bytes = None;
    if let Some(job) = session() {
        helpers(job, stats);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{argv, launch_inner, tests::live_tree, wait};
    use super::*;
    use tokio::time::{Duration, sleep, timeout};

    fn snapshot(job: &OwnedHandle) -> LocalStats {
        let mut stats = LocalStats::default();
        helpers(job, &mut stats);
        stats
    }

    #[test]
    fn current_process_reports_accumulated_cpu() {
        // Also used as a deterministic, single-process workload by the parent
        // test. Avoid assuming that any particular wall time is CPU time.
        // SAFETY: the current process pseudo-handle remains valid for the test.
        let process = unsafe { GetCurrentProcess() };
        let start = process_cpu_ms(process).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while process_cpu_ms(process).unwrap() < start + 32 {
            assert!(std::time::Instant::now() < deadline);
            for _ in 0..4096 {
                std::hint::spin_loop();
            }
        }
    }

    #[tokio::test]
    async fn nested_jobs_count_live_members_and_keep_retired_cpu_once() {
        // An isolated accounting root keeps this assertion independent of
        // any other tests which are also launching supervised processes.
        let group = private_job().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let initial = snapshot(&group);
        assert_eq!(initial.helper_count, Some(0));
        assert_eq!(initial.helper_cpu_ms, Some(0));
        assert_eq!(initial.helper_rss_bytes, Some(0));
        assert_eq!(resident_members(&group, 1), None);
        assert_eq!(resident_members(&group, MAX_MEMBERS as u32 + 1), None);

        let tree = live_tree(dir.path(), Some(&group)).await;
        let sample = snapshot(&group);
        let nested = snapshot(&tree._job);
        // Win32 can charge a console host to both jobs. live_tree also
        // proves membership of the grandchild using its own process ID.
        assert!(matches!(sample.helper_count, Some(2..=3)));
        assert_eq!(sample.helper_count, nested.helper_count);
        assert!(sample.helper_rss_bytes.unwrap_or(0) > 0);
        assert!(nested.helper_rss_bytes.unwrap_or(0) > 0);
        drop(tree._job);
        timeout(Duration::from_secs(4), wait(&tree.process))
            .await
            .unwrap()
            .unwrap();
        timeout(Duration::from_secs(4), async {
            loop {
                let sample = snapshot(&group);
                if sample.helper_count == Some(0) {
                    assert_eq!(sample.helper_rss_bytes, Some(0));
                    break;
                }
                sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap();

        // A short, CPU-bound command finishes entirely between two samples.
        // Use a fresh parent to exclude delayed charges for the killed tree.
        // Compare the two Job accounting levels before and after closing the
        // private job. Reading the process clock also proves it did real work.
        let group = private_job().unwrap();
        let short = launch_inner(
            &std::env::current_exe().unwrap(),
            &argv(&[
                "--exact",
                "sidecars::windows::accounting::tests::current_process_reports_accumulated_cpu",
                "--test-threads=1",
            ]),
            dir.path(),
            None,
            Some(&group),
        )
        .unwrap();
        assert_eq!(
            timeout(Duration::from_secs(12), wait(&short.process))
                .await
                .unwrap()
                .unwrap(),
            0
        );
        let used = process_cpu_ms(short.process.as_raw_handle()).unwrap();
        assert!(used >= 32);
        // The console host can retire after the last application thread.
        timeout(Duration::from_secs(4), async {
            while snapshot(&group).helper_count != Some(0) {
                sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        let charged = snapshot(&short._job).helper_cpu_ms.unwrap();
        assert!(charged > 0);
        assert_eq!(snapshot(&group).helper_cpu_ms, Some(charged));
        drop(short._job);
        let retired = snapshot(&group);
        assert_eq!(retired.helper_count, Some(0));
        assert_eq!(retired.helper_rss_bytes, Some(0));
        assert_eq!(retired.helper_cpu_ms, Some(charged));
        assert_eq!(snapshot(&group).helper_cpu_ms, Some(charged));
    }
}
