use super::*;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    process::{Command, Stdio},
    time::Instant,
};

fn fixture(mode: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let worker = root.path().join("worker");
    let runtime = root.path().join("runtime");
    fs::write(&runtime, b"mock runtime, never loaded").unwrap();
    let script = format!(
        r#"#!/usr/bin/env python3
import json,os,sys,time,struct
mode={mode:?}
init=json.loads(sys.stdin.readline())
if mode=='startup_timeout':time.sleep(20)
if init.get('snapshot_directory'):
    open(os.path.join(init['snapshot_directory'],'owned-copy'),'wb').write(b'fixture')
if mode=='observe':
    observed={{'environment':sorted(os.environ),'runtime':init['runtime_library'],'runtime_bytes':open(init['runtime_library'],'rb').read().decode()}}
    open(os.path.join(init['model_directory'],'observed'),'w').write(json.dumps(observed))
def send(value):
    print(json.dumps(value),flush=True)
send({{'kind':'Ready','version':{version:?} if mode!='version' else 'wrong','pid':os.getpid(),'recipe':'fixture:v1'}})
if mode=='blocked_input':time.sleep(20)
for line in sys.stdin:
    if mode=='wire':
        with open(os.path.join(init['model_directory'],'requests'),'ab') as frames:frames.write(line.encode())
    request=json.loads(line)
    if mode=='timeout':time.sleep(20)
    if mode=='crash':os._exit(7)
    if mode=='oversize':print('x'*70000,flush=True);continue
    if mode=='malformed':print('{{',flush=True);continue
    if mode=='provider':send({{'kind':'Failure','id':request['id'],'output_error':False,'message':'x'*9000}});continue
    bits=struct.unpack('<Q',struct.pack('<d',-0.0))[0]
    if mode=='nonfinite':bits=0x7ff8000000000000
    scores=[bits for _ in request['documents']]
    if mode=='count':scores=[]
    send({{'kind':'Scores','id':request['id']+(1 if mode=='id' else 0),'scores':scores}})
if mode=='hang_exit':time.sleep(20)
open(os.path.join(init['model_directory'],'closed'),'w').write('yes')
"#,
        version = crate::VERSION
    );
    install(&worker, &script);
    (root, worker, runtime)
}

// A separate process writes the executable. A file this multi-threaded test
// process had open for writing can still be held by a concurrently forked
// child, and Linux then refuses to execute it (ETXTBSY).
fn install(worker: &Path, script: &str) {
    let source = worker.with_extension("source");
    fs::write(&source, script).unwrap();
    assert!(Command::new("/bin/cp")
        .arg(&source)
        .arg(worker)
        .status()
        .unwrap()
        .success());
    fs::remove_file(&source).unwrap();
    fs::set_permissions(worker, fs::Permissions::from_mode(0o700)).unwrap();
}

fn gone(pid: u32) -> bool {
    !Command::new("/bin/kill")
        .args(["-0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}

#[test]
fn graceful_drop_reaps_worker_preserves_originals_and_removes_only_private_snapshots() {
    let (root, worker, runtime) = fixture("good");
    let original = root.path().join("original");
    fs::write(&original, b"retain original").unwrap();
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let mut model = ProcessReranker::multilingual_minilm_v2_from_snapshot(
        ProcessOptions::new(worker),
        root.path(),
        &runtime,
        2,
        &copies,
    )
    .unwrap();
    let pid = model.worker_id();
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 1);
    assert!(matches!(
        model.score(&"q".repeat(16385), &["d"]),
        Err(RerankError::Budget(_))
    ));
    let scores = model.score("q", &["a", "b"]).unwrap();
    assert_eq!(
        scores.iter().map(|f| f.to_bits()).collect::<Vec<_>>(),
        vec![(-0.0f64).to_bits(); 2]
    );
    let escaped = "\u{1}".repeat(64 * 1024);
    assert!(matches!(
        model.score("q", &[escaped.as_str(); 32]),
        Err(RerankError::Budget(_))
    ));
    // About twelve MiB on the wire exercises sixfold JSON escaping and pipe
    // backpressure, without loading a native model or exceeding text limits.
    let scores = model.score("q", &[escaped.as_str(); 31]).unwrap();
    assert_eq!(scores.len(), 31);
    assert!(scores.iter().all(|s| s.to_bits() == (-0.0f64).to_bits()));
    assert_eq!(model.score("q", &["recovery"]).unwrap().len(), 1);
    drop(model);
    assert!(gone(pid));
    assert!(root.path().join("closed").is_file());
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 0);
    assert_eq!(fs::read(original).unwrap(), b"retain original");
    assert!(runtime.is_file());
}

#[test]
fn malformed_mismatched_and_nonfinite_worker_outputs_fail_closed_and_stop_the_worker() {
    for mode in [
        "oversize",
        "malformed",
        "id",
        "count",
        "nonfinite",
        "provider",
        "crash",
    ] {
        let (root, worker, runtime) = fixture(mode);
        let mut model = ProcessReranker::multilingual_minilm_v2_from_snapshot(
            ProcessOptions::new(worker),
            root.path(),
            runtime,
            2,
            root.path(),
        )
        .unwrap();
        let pid = model.worker_id();
        let error = model.score("q", &["d"]).unwrap_err();
        match mode {
            "count" => assert!(matches!(
                error,
                RerankError::ScoreCount {
                    expected: 1,
                    actual: 0
                }
            )),
            "nonfinite" => assert_eq!(error, RerankError::NonFiniteScore(1)),
            "provider" => {
                assert!(matches!(error, RerankError::Provider(ref message) if message.len()<=2048))
            }
            _ => assert!(matches!(
                error,
                RerankError::Output(_) | RerankError::Provider(_)
            )),
        }
        assert!(gone(pid), "{mode}");
        assert!(model.score("q", &["d"]).is_err());
    }
}

#[test]
fn timeout_and_noncooperative_exit_are_reaped_without_affecting_the_parent() {
    for mode in ["timeout", "blocked_input", "hang_exit"] {
        let (root, worker, runtime) = fixture(mode);
        let options = ProcessOptions::new(worker)
            .with_timeouts(Duration::from_secs(5), Duration::from_millis(100))
            .unwrap();
        let mut model = ProcessReranker::multilingual_minilm_v2_from_snapshot(
            options,
            root.path(),
            runtime,
            2,
            root.path(),
        )
        .unwrap();
        let pid = model.worker_id();
        let start = Instant::now();
        if mode != "hang_exit" {
            let document = "x".repeat(64 * 1024);
            assert!(matches!(
                model.score("q", &[document.as_str(); 31]),
                Err(RerankError::Provider(_))
            ));
        }
        drop(model);
        assert!(start.elapsed() < Duration::from_secs(5));
        assert!(gone(pid));
    }
}

#[test]
fn startup_identity_and_invalid_configuration_do_not_publish_a_model() {
    let (root, worker, runtime) = fixture("version");
    assert!(matches!(
        ProcessReranker::multilingual_minilm_v2_from_snapshot(
            ProcessOptions::new(worker),
            root.path(),
            runtime,
            2,
            root.path()
        ),
        Err(RerankError::Output(_))
    ));
    assert!(ProcessOptions::new("unused")
        .with_timeouts(Duration::ZERO, Duration::from_secs(1))
        .is_err());
    assert!(matches!(
        ProcessReranker::multilingual_minilm_v2_from_snapshot(
            ProcessOptions::new("unused"),
            "missing",
            "missing",
            65,
            "missing"
        ),
        Err(RerankError::Configuration(_))
    ));
}

#[test]
fn blocked_initialization_is_cancelled_and_its_private_directory_is_removed() {
    let (root, worker, runtime) = fixture("startup_timeout");
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let options = ProcessOptions::new(worker)
        .with_timeouts(Duration::from_millis(100), Duration::from_secs(1))
        .unwrap();
    let start = Instant::now();
    assert!(matches!(
        ProcessReranker::multilingual_minilm_v2_from_snapshot(
            options,
            root.path(),
            runtime,
            2,
            &copies
        ),
        Err(RerankError::Provider(_))
    ));
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(fs::read_dir(copies).unwrap().count(), 0);
}

#[test]
fn explicit_recreation_after_crashes_reuses_the_parent_without_retaining_workers_or_copies() {
    let (root, worker, runtime) = fixture("crash");
    let script = fs::read_to_string(&worker).unwrap();
    let original = root.path().join("original");
    fs::write(&original, b"retain across failures").unwrap();
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    for mode in ["crash", "good", "crash", "good"] {
        install(
            &worker,
            &script.replace("mode=\"crash\"", &format!("mode={mode:?}")),
        );
        let mut model = ProcessReranker::multilingual_minilm_v2_from_snapshot(
            ProcessOptions::new(&worker),
            root.path(),
            &runtime,
            2,
            &copies,
        )
        .unwrap();
        let pid = model.worker_id();
        let result = model.score("query", &["document"]);
        assert_eq!(result.is_ok(), mode == "good");
        if mode == "crash" {
            assert!(gone(pid));
            assert!(model.score("query", &["document"]).is_err());
        }
        drop(model);
        assert!(gone(pid));
        assert_eq!(fs::read_dir(&copies).unwrap().count(), 0);
        assert_eq!(fs::read(&original).unwrap(), b"retain across failures");
        assert!(runtime.is_file());
    }
}

#[test]
fn worker_environment_is_reduced_and_verified_runtime_copies_are_loaded() {
    let (root, worker, runtime) = fixture("observe");
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let bytes = fs::metadata(&runtime).unwrap().len();
    let digest = {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(fs::read(&runtime).unwrap()))
    };
    let options = ProcessOptions::new(&worker)
        .with_runtime_identity(bytes, &digest)
        .unwrap();
    let model = ProcessReranker::multilingual_minilm_v2_from_snapshot(
        options,
        root.path(),
        &runtime,
        2,
        &copies,
    )
    .unwrap();
    let pid = model.worker_id();
    let observed: serde_json::Value =
        serde_json::from_slice(&fs::read(root.path().join("observed")).unwrap()).unwrap();
    for name in observed["environment"].as_array().unwrap() {
        let name = name.as_str().unwrap();
        assert!(
            transport::WORKER_ENVIRONMENT.contains(&name) || name.starts_with("__"),
            "worker inherited {name}"
        );
    }
    let loaded = PathBuf::from(observed["runtime"].as_str().unwrap());
    assert!(loaded.starts_with(copies.canonicalize().unwrap()));
    assert_ne!(loaded, runtime.canonicalize().unwrap());
    assert_eq!(observed["runtime_bytes"], "mock runtime, never loaded");
    drop(model);
    assert!(gone(pid));
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 0);
    assert!(runtime.is_file());

    let wrong = ProcessOptions::new(&worker)
        .with_runtime_identity(bytes, &"0".repeat(64))
        .unwrap();
    let rejected = ProcessReranker::multilingual_minilm_v2_from_snapshot(
        wrong,
        root.path(),
        &runtime,
        2,
        &copies,
    );
    assert!(matches!(rejected, Err(RerankError::Provider(_))));
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 0);
    for (size, hash) in [
        (0, digest.as_str()),
        (bytes, "ABC"),
        ((1 << 30) + 1, digest.as_str()),
    ] {
        assert!(matches!(
            ProcessOptions::new(&worker).with_runtime_identity(size, hash),
            Err(RerankError::Configuration(_))
        ));
    }
}

#[test]
fn pool_bounds_live_workers_rejects_overflow_and_replaces_failed_workers() {
    let (root, worker, runtime) = fixture("good");
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let pool = std::sync::Arc::new(
        ProcessPool::multilingual_minilm_v2_from_snapshot(
            ProcessOptions::new(&worker),
            root.path(),
            &runtime,
            2,
            &copies,
            2,
            4,
        )
        .unwrap(),
    );
    let peak = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let handles: Vec<_> = (0..16)
        .map(|_| {
            let pool = std::sync::Arc::clone(&pool);
            let peak = std::sync::Arc::clone(&peak);
            std::thread::spawn(move || {
                let started = Instant::now();
                match pool.acquire(Duration::from_secs(20)) {
                    Ok(mut lease) => {
                        peak.fetch_max(pool.live_workers(), std::sync::atomic::Ordering::SeqCst);
                        let scores = lease.score("q", &["a", "b"]).unwrap();
                        assert!(scores.iter().all(|s| s.to_bits() == (-0.0f64).to_bits()));
                        std::thread::sleep(Duration::from_millis(150));
                        (true, started.elapsed())
                    }
                    Err(RerankError::Busy(_)) => (false, started.elapsed()),
                    Err(other) => panic!("unexpected {other:?}"),
                }
            })
        })
        .collect();
    let outcomes: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(peak.load(std::sync::atomic::Ordering::SeqCst) <= 2);
    let served = outcomes.iter().filter(|(ok, _)| *ok).count();
    let busy: Vec<_> = outcomes.iter().filter(|(ok, _)| !*ok).collect();
    assert!(served >= 6, "served {served}");
    assert!(!busy.is_empty());
    assert!(busy
        .iter()
        .all(|(_, waited)| *waited < Duration::from_millis(50)));
    assert!(pool.live_workers() <= 2);

    let mut lease = pool.acquire(Duration::from_secs(5)).unwrap();
    let pid = lease.worker_id().unwrap();
    assert!(Command::new("/bin/kill")
        .args(["-9", &pid.to_string()])
        .status()
        .unwrap()
        .success());
    assert!(lease.score("q", &["a"]).is_err());
    drop(lease);
    assert!(gone(pid));
    let mut replacement = pool.acquire(Duration::from_secs(5)).unwrap();
    assert_eq!(replacement.score("q", &["a"]).unwrap().len(), 1);
    drop(replacement);
    assert!(pool.live_workers() <= 2);
    drop(std::sync::Arc::try_unwrap(pool).ok().unwrap());
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 0);

    assert!(ProcessPool::multilingual_minilm_v2_from_snapshot(
        ProcessOptions::new(&worker),
        root.path(),
        &runtime,
        2,
        &copies,
        0,
        4
    )
    .is_err());
}

#[test]
fn a_lease_stays_failed_after_a_later_locally_rejected_request() {
    let (root, worker, runtime) = fixture("good");
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let pool = ProcessPool::multilingual_minilm_v2_from_snapshot(
        ProcessOptions::new(&worker),
        root.path(),
        &runtime,
        2,
        &copies,
        1,
        1,
    )
    .unwrap();
    let mut lease = pool.acquire(Duration::from_secs(5)).unwrap();
    let pid = lease.worker_id().unwrap();
    assert!(Command::new("/bin/kill")
        .args(["-9", &pid.to_string()])
        .status()
        .unwrap()
        .success());
    assert!(lease.score("q", &["a"]).is_err());
    assert_eq!(lease.score(" ", &["a"]), Err(RerankError::EmptyQuery));
    drop(lease);
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 0);
    let mut replacement = pool.acquire(Duration::from_secs(5)).unwrap();
    assert_ne!(replacement.worker_id(), Some(pid));
    assert_eq!(replacement.score("q", &["a"]).unwrap().len(), 1);
}

#[test]
fn a_locally_rejected_request_keeps_a_healthy_worker_in_the_pool() {
    let (root, worker, runtime) = fixture("good");
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let pool = ProcessPool::multilingual_minilm_v2_from_snapshot(
        ProcessOptions::new(&worker),
        root.path(),
        &runtime,
        2,
        &copies,
        1,
        1,
    )
    .unwrap();
    let mut lease = pool.acquire(Duration::from_secs(5)).unwrap();
    let pid = lease.worker_id().unwrap();
    assert_eq!(
        lease.score("q", &[" \n"]),
        Err(RerankError::Output("empty document passed to local scorer"))
    );
    assert_eq!(lease.score(" ", &["a"]), Err(RerankError::EmptyQuery));
    let oversized = "x".repeat(64 * 1024 + 1);
    assert_eq!(
        lease.score("q", &[oversized.as_str()]),
        Err(RerankError::Budget("worker input"))
    );
    assert_eq!(lease.score("q", &["a"]).unwrap().len(), 1);
    drop(lease);
    let mut again = pool.acquire(Duration::from_secs(5)).unwrap();
    assert_eq!(again.worker_id(), Some(pid));
    assert_eq!(
        again.score("q", &[" "]).unwrap_err(),
        RerankError::Output("empty document passed to local scorer")
    );
    drop(again);
    let mut third = pool.acquire(Duration::from_secs(5)).unwrap();
    assert_eq!(third.worker_id(), Some(pid));
    assert_eq!(third.score("q", &["a", "b"]).unwrap().len(), 2);
    drop(third);
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 1);
}

#[test]
fn the_private_snapshot_directory_is_accessible_to_its_owner_only() {
    let (root, worker, runtime) = fixture("good");
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let reranker = ProcessReranker::multilingual_minilm_v2_from_snapshot(
        ProcessOptions::new(&worker),
        root.path(),
        &runtime,
        2,
        &copies,
    )
    .unwrap();
    let snapshots: Vec<_> = fs::read_dir(&copies)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(snapshots.len(), 1);
    let mode = fs::metadata(&snapshots[0]).unwrap().permissions().mode();
    assert_eq!(mode & 0o077, 0, "mode {mode:o}");
    drop(reranker);
}

fn exited(pid: u32) -> bool {
    let output = Command::new("/bin/ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    let state = String::from_utf8_lossy(&output.stdout);
    let state = state.trim();
    state.is_empty() || (state.starts_with('Z') && !state.contains('l'))
}

fn end_while_idle(pid: u32) {
    assert!(Command::new("/bin/kill")
        .args(["-9", &pid.to_string()])
        .status()
        .unwrap()
        .success());
    let until = Instant::now() + Duration::from_secs(5);
    while !exited(pid) {
        assert!(Instant::now() < until, "worker {pid} did not exit");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn an_idle_worker_that_exited_is_replaced_before_it_is_handed_out() {
    let (root, worker, runtime) = fixture("good");
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let pool = ProcessPool::multilingual_minilm_v2_from_snapshot(
        ProcessOptions::new(&worker),
        root.path(),
        &runtime,
        2,
        &copies,
        1,
        1,
    )
    .unwrap();
    let mut lease = pool.acquire(Duration::from_secs(5)).unwrap();
    assert_eq!(lease.score("q", &["a"]).unwrap().len(), 1);
    let pid = lease.worker_id().unwrap();
    drop(lease);
    assert_eq!(pool.live_workers(), 1);
    end_while_idle(pid);

    let mut replacement = pool.acquire(Duration::from_secs(5)).unwrap();
    assert_ne!(replacement.worker_id(), Some(pid));
    assert_eq!(replacement.score("q", &["a", "b"]).unwrap().len(), 2);
    assert!(gone(pid));
    assert_eq!(pool.live_workers(), 1);
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 1);
    assert!(matches!(
        pool.acquire(Duration::from_millis(30)),
        Err(RerankError::Busy(_))
    ));
    drop(replacement);
    drop(pool);
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 0);
}

#[test]
fn a_healthy_idle_worker_is_preferred_and_exited_ones_free_their_slots() {
    let (root, worker, runtime) = fixture("good");
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let pool = ProcessPool::multilingual_minilm_v2_from_snapshot(
        ProcessOptions::new(&worker),
        root.path(),
        &runtime,
        2,
        &copies,
        3,
        1,
    )
    .unwrap();
    let mut leases: Vec<_> = (0..3)
        .map(|_| pool.acquire(Duration::from_secs(5)).unwrap())
        .collect();
    for lease in &mut leases {
        assert_eq!(lease.score("q", &["a"]).unwrap().len(), 1);
    }
    let pids: Vec<u32> = leases
        .iter()
        .map(|lease| lease.worker_id().unwrap())
        .collect();
    for lease in leases {
        drop(lease);
    }
    assert_eq!(pool.live_workers(), 3);
    end_while_idle(pids[2]);
    end_while_idle(pids[1]);

    let mut healthy = pool.acquire(Duration::from_secs(5)).unwrap();
    assert_eq!(healthy.worker_id(), Some(pids[0]));
    assert_eq!(healthy.score("q", &["a"]).unwrap().len(), 1);
    assert!(gone(pids[1]) && gone(pids[2]));
    assert_eq!(pool.live_workers(), 1);
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 1);

    let second = pool.acquire(Duration::from_secs(5)).unwrap();
    let third = pool.acquire(Duration::from_secs(5)).unwrap();
    assert!(!pids.contains(&second.worker_id().unwrap()));
    assert!(!pids.contains(&third.worker_id().unwrap()));
    assert_eq!(pool.live_workers(), 3);
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 3);
    drop((healthy, second, third));
    drop(pool);
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 0);
}

#[cfg(target_os = "linux")]
const COLLECTED_ELSEWHERE: &str = "reranking::process::tests::collected_elsewhere_inner";

// With SIGCHLD ignored the kernel collects exited children itself, so
// `try_wait` reports an error instead of a status. An ignored disposition
// survives exec, so `env --ignore-signal` runs the inner test in its own process
// without unsafe code. A shell `trap '' CHLD` does not ignore the signal in
// dash, which is why the inner test checks the mask first. The inner run waits
// on no child of its own.
#[cfg(target_os = "linux")]
#[test]
fn a_pool_replaces_an_idle_worker_that_was_collected_elsewhere() {
    let (root, worker, runtime) = fixture("good");
    let copies = root.path().join("copies");
    fs::create_dir(&copies).unwrap();
    let output = Command::new("/usr/bin/env")
        .arg("--ignore-signal=CHLD")
        .arg(std::env::current_exe().unwrap())
        .args([COLLECTED_ELSEWHERE, "--exact", "--ignored", "--nocapture"])
        .env("AIRUST_COLLECTED_ROOT", root.path())
        .env("AIRUST_COLLECTED_WORKER", &worker)
        .env("AIRUST_COLLECTED_RUNTIME", &runtime)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read_dir(&copies).unwrap().count(), 0);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "runs only inside a_pool_replaces_an_idle_worker_that_was_collected_elsewhere"]
fn collected_elsewhere_inner() {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let ignored = status
        .lines()
        .find_map(|line| line.strip_prefix("SigIgn:"))
        .map(|mask| u64::from_str_radix(mask.trim(), 16).unwrap())
        .unwrap();
    assert_ne!(ignored & (1 << 16), 0, "SIGCHLD is not ignored");
    let root = PathBuf::from(std::env::var_os("AIRUST_COLLECTED_ROOT").unwrap());
    let copies = root.join("copies");
    let pool = ProcessPool::multilingual_minilm_v2_from_snapshot(
        ProcessOptions::new(std::env::var_os("AIRUST_COLLECTED_WORKER").unwrap()),
        &root,
        std::env::var_os("AIRUST_COLLECTED_RUNTIME").unwrap(),
        2,
        &copies,
        1,
        1,
    )
    .unwrap();
    let mut lease = pool.acquire(Duration::from_secs(5)).unwrap();
    assert_eq!(lease.score("q", &["a"]).unwrap().len(), 1);
    let pid = lease.worker_id().unwrap();
    drop(lease);
    // Waiting reports an error here once kill has exited, because the kernel
    // collects it; the loop below checks the actual outcome.
    let _ = Command::new("/bin/kill")
        .args(["-9", &pid.to_string()])
        .status();
    let proc_entry = PathBuf::from(format!("/proc/{pid}"));
    let until = Instant::now() + Duration::from_secs(5);
    while proc_entry.exists() {
        assert!(Instant::now() < until, "worker {pid} was not collected");
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut replacement = pool.acquire(Duration::from_secs(5)).unwrap();
    assert_ne!(replacement.worker_id(), Some(pid));
    assert_eq!(replacement.score("q", &["a", "b"]).unwrap().len(), 2);
    assert_eq!(pool.live_workers(), 1);
    drop(replacement);
    drop(pool);
}

#[test]
fn sender_preserves_exact_frames_and_advances_id_only_for_submitted_requests() {
    let (root, worker, runtime) = fixture("wire");
    let mut model = ProcessReranker::multilingual_minilm_v2_from_snapshot(
        ProcessOptions::new(worker),
        root.path(),
        runtime,
        1,
        root.path(),
    )
    .unwrap();
    let docs = ["é", "line\n\t", "é"];
    assert_eq!(
        model
            .score("a\"b\\c", &docs)
            .unwrap()
            .iter()
            .map(|s| s.to_bits())
            .collect::<Vec<_>>(),
        vec![(-0.0f64).to_bits(); 3]
    );
    assert!(matches!(model.score("", &[]), Err(RerankError::EmptyQuery)));
    assert!(model.score("q", &[]).unwrap().is_empty());
    assert!(matches!(
        model.score("q", &["x"; 129]),
        Err(RerankError::Budget("worker input"))
    ));
    assert_eq!(model.next_id, 2);
    model.score("次", &["x"]).unwrap();
    model.next_id = u64::MAX;
    assert!(matches!(
        model.score("", &["x"]),
        Err(RerankError::EmptyQuery)
    ));
    assert!(matches!(
        model.score("q", &["x"]),
        Err(RerankError::Configuration("worker request ID exhausted"))
    ));
    assert_eq!(model.next_id, u64::MAX);
    let expected = concat!(
        r#"{"id":1,"query":"a\"b\\c","documents":["é","line\n\t","é"]}"#,
        "\n",
        r#"{"id":2,"query":"次","documents":["x"]}"#,
        "\n",
    );
    assert_eq!(
        fs::read(root.path().join("requests")).unwrap(),
        expected.as_bytes()
    );
}
