#![cfg(feature = "cli")]

use std::{fs, process::Command};

#[cfg(all(unix, feature = "web"))]
mod server_stop {
    use std::{
        env, fs,
        io::{BufRead, BufReader, Read, Write},
        net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
        os::unix::{fs::PermissionsExt, process::ExitStatusExt},
        path::Path,
        process::{Child, Command, Stdio},
        thread,
        time::{Duration, Instant},
    };

    struct TestChild(Child);

    impl TestChild {
        fn kill_and_reap(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    impl Drop for TestChild {
        fn drop(&mut self) {
            if matches!(self.0.try_wait(), Ok(None) | Err(_)) {
                self.kill_and_reap();
            }
        }
    }

    fn command(directory: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_airust"));
        command
            .current_dir(directory)
            .env("AIRUST_RUNTIME_DIR", directory)
            .env("AIRUST_BIND_ADDR", "127.0.0.1")
            .env("TOKIO_WORKER_THREADS", "2")
            .env_remove("AIRUST_API_TOKEN")
            .env_remove("AIRUST_ENABLE_ADMIN")
            .env_remove("AIRUST_ALLOWED_HOSTS");
        command
    }

    fn reserve_console(main: TcpListener, last: u16) -> Option<(TcpListener, TcpListener)> {
        let port = main.local_addr().unwrap().port();
        let console = port.checked_add(1).filter(|port| *port <= last)?;
        TcpListener::bind((Ipv4Addr::LOCALHOST, console))
            .ok()
            .map(|listener| (main, listener))
    }

    fn reserve_ports() -> (TcpListener, TcpListener) {
        match (
            env::var("AIRUST_TEST_PORT_FIRST"),
            env::var("AIRUST_TEST_PORT_LAST"),
        ) {
            (Ok(first), Ok(last)) => {
                let first: u16 = first.parse().expect("invalid first test port");
                let last: u16 = last.parse().expect("invalid last test port");
                assert!(first > 0 && first < last, "invalid test port range");
                (first..last).find_map(|port| {
                    let main = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).ok()?;
                    reserve_console(main, last)
                })
            }
            (Err(env::VarError::NotPresent), Err(env::VarError::NotPresent)) => {
                (0..32).find_map(|_| {
                    let main = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
                    reserve_console(main, u16::MAX)
                })
            }
            _ => panic!("set both test port limits or neither"),
        }
        .expect("no available pair of loopback ports for the web server and console")
    }

    fn serves_status(port: u16) -> std::io::Result<bool> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let timeout = Duration::from_millis(200);
        let mut stream = TcpStream::connect_timeout(&address, timeout)?;
        stream.set_read_timeout(Some(timeout))?;
        stream.set_write_timeout(Some(timeout))?;
        write!(
            stream,
            "GET /api/status HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
        )?;
        let mut status = String::new();
        BufReader::new(stream).read_line(&mut status)?;
        Ok(status.split_whitespace().nth(1) == Some("200"))
    }

    #[test]
    fn stop_signals_the_running_web_server_and_removes_its_record() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        let stdout = path.join("server.stdout");
        let stderr = path.join("server.stderr");
        let mut start = command(path);
        let (main, console) = reserve_ports();
        let port = main.local_addr().unwrap().port();
        start
            .args(["--port", &port.to_string()])
            .stdin(Stdio::null())
            .stdout(fs::File::create(&stdout).unwrap())
            .stderr(fs::File::create(&stderr).unwrap());
        drop((main, console));
        let mut server = TestChild(start.spawn().unwrap());
        let pid = server.0.id();
        let expected = format!("AIRust web server running at http://localhost:{port}");
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let exited = server.0.try_wait().unwrap();
            assert!(
                exited.is_none() && Instant::now() < deadline,
                "server failed to start on port {port}: {exited:?}, {}",
                fs::read_to_string(&stderr).unwrap()
            );
            if fs::read_to_string(&stdout)
                .unwrap()
                .lines()
                .any(|line| line == expected)
                && serves_status(port).unwrap_or_default()
            {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }

        let state = path.join("server.json");
        let record: serde_json::Value = serde_json::from_slice(&fs::read(&state).unwrap()).unwrap();
        assert_eq!(record["pid"], pid);
        let mut stop = TestChild(
            command(path)
                .arg("stop")
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let deadline = Instant::now() + Duration::from_secs(10);
        let stopped = loop {
            match stop.0.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
                Ok(None) => {
                    stop.kill_and_reap();
                    panic!("stop did not return within ten seconds");
                }
                Err(error) => {
                    stop.kill_and_reap();
                    panic!("could not query stop process status: {error}");
                }
            }
        };
        let mut stdout = Vec::new();
        stop.0
            .stdout
            .take()
            .unwrap()
            .read_to_end(&mut stdout)
            .unwrap();
        let mut stderr = Vec::new();
        stop.0
            .stderr
            .take()
            .unwrap()
            .read_to_end(&mut stderr)
            .unwrap();
        assert_eq!(stopped.code(), Some(0), "{stderr:?}");
        assert_eq!(stdout, format!("AIRust stopped (PID: {pid})\n").as_bytes());
        assert!(stderr.is_empty());

        let deadline = Instant::now() + Duration::from_secs(10);
        let status = loop {
            if let Some(status) = server.0.try_wait().unwrap() {
                break status;
            }
            assert!(
                Instant::now() < deadline,
                "server PID {pid} did not exit after stop"
            );
            thread::sleep(Duration::from_millis(20));
        };
        assert_eq!(status.signal(), Some(15));
        assert!(!state.try_exists().unwrap(), "stop left server.json behind");
        println!("HTTP 200 on 127.0.0.1:{port}, stop exit 0, PID {pid} reaped after SIGTERM, state removed");
    }
}

#[cfg(unix)]
#[test]
fn args_os_airust_rejects_non_utf8_text() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    let binary = env!("CARGO_BIN_EXE_airust");
    let unknown = Command::new(binary).arg("--unknown").output().unwrap();
    let invalid = OsStr::from_bytes(b"\xfftext");
    for args in [
        vec![invalid],
        vec![OsStr::new("--port"), invalid],
        vec![
            OsStr::new("cli"),
            OsStr::new("query"),
            OsStr::new("simple"),
            invalid,
        ],
    ] {
        let output = Command::new(binary).args(args).output().unwrap();
        assert_eq!(output.status.code(), unknown.status.code());
        assert!(output.stdout.is_empty());
        assert!(output
            .stderr
            .starts_with(b"Error: Unknown command or option: "));
    }
}

#[cfg(unix)]
#[test]
fn args_os_airust_loads_and_saves_non_utf8_paths() {
    use std::{
        ffi::OsStr,
        io::Write,
        os::unix::ffi::OsStrExt,
        process::{Output, Stdio},
    };

    let dir = tempfile::tempdir().unwrap();
    let name = OsStr::from_bytes(b"\xffknowledge.json ");
    let invoke = |lines: &[&[u8]]| -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_airust"))
            .args(["cli", "knowledge"])
            .current_dir(dir.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        input.write_all(&lines.concat()).unwrap();
        drop(input);
        child.wait_with_output().unwrap()
    };
    let saved = invoke(&[b"1\nquestion\nanswer\n\n\n", name.as_bytes(), b"\nn\n"]);
    assert!(saved.status.success());
    assert!(saved.stderr.is_empty());
    assert!(String::from_utf8(saved.stdout)
        .unwrap()
        .contains("\u{fffd}knowledge.json"));
    let path = dir.path().join(name);
    assert!(path.is_file());
    let loaded = invoke(&[b"2\n", name.as_bytes(), b"\n3\n"]);
    assert!(loaded.status.success());
    assert!(loaded.stderr.is_empty());
    assert!(String::from_utf8(loaded.stdout)
        .unwrap()
        .contains("Knowledge base loaded! 1 examples found."));
}

#[cfg(unix)]
#[test]
fn args_os_merge_preserves_non_utf8_paths_and_rejects_non_utf8_options() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    let binary = env!("CARGO_BIN_EXE_merge_kb");
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join(OsStr::from_bytes(b"\xffsource.json"));
    let output_path = dir.path().join(OsStr::from_bytes(b"\xffoutput.json"));
    fs::write(
        &input,
        br#"[{"input":"question","output":"answer","weight":1.0}]"#,
    )
    .unwrap();
    let output = Command::new(binary)
        .arg(&input)
        .arg("--output")
        .arg(&output_path)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert!(output.stderr.is_empty());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("\u{fffd}output.json"));
    assert_eq!(
        airust::KnowledgeBase::load(output_path)
            .unwrap()
            .get_examples()
            .len(),
        1
    );

    let unknown = Command::new(binary).arg("--unknown").output().unwrap();
    let output = Command::new(binary)
        .arg(OsStr::from_bytes(b"--\xffoption"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), unknown.status.code());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.starts_with(b"Merge failed: Unknown option: "));
}

#[test]
fn cli_reports_version_and_rejects_invalid_ports_before_starting() {
    let version = Command::new(env!("CARGO_BIN_EXE_airust"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8(version.stdout)
        .unwrap()
        .contains(env!("CARGO_PKG_VERSION")));
    for args in [vec!["--port"], vec!["--port", "0"], vec!["--port", "65535"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_airust"))
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
    }
}

#[test]
fn merge_is_repeatable_and_never_reads_its_destination_as_a_source() {
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir(temp.path().join("knowledge")).unwrap();
    let source = temp.path().join("knowledge/source.json");
    fs::write(
        &source,
        r#"[{"input":"rust","output":"answer","metadata":{"source":"fixture"}}]"#,
    )
    .unwrap();
    for _ in 0..2 {
        let output = Command::new(env!("CARGO_BIN_EXE_merge_kb"))
            .current_dir(temp.path())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let merged = airust::KnowledgeBase::load(temp.path().join("knowledge/train.json")).unwrap();
        assert_eq!(merged.get_examples().len(), 1);
        assert!(merged.get_examples()[0].metadata.is_some());
    }
    let destination = temp.path().join("knowledge/train.json");
    let before = fs::read(&destination).unwrap();
    fs::write(&source, "invalid json").unwrap();
    let failed = Command::new(env!("CARGO_BIN_EXE_merge_kb"))
        .current_dir(temp.path())
        .output()
        .unwrap();
    assert!(!failed.status.success());
    assert_eq!(before, fs::read(&destination).unwrap());
    fs::remove_file(&source).unwrap();
    let no_sources = Command::new(env!("CARGO_BIN_EXE_merge_kb"))
        .current_dir(temp.path())
        .output()
        .unwrap();
    assert!(!no_sources.status.success());
    assert_eq!(before, fs::read(&destination).unwrap());
}

#[test]
fn query_text_is_not_parsed_as_server_options() {
    let output = Command::new(env!("CARGO_BIN_EXE_airust"))
        .args(["cli", "query", "simple", "--help", "--port", "0"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .starts_with("Answer:"));
    for args in [
        vec!["unknown-command"],
        vec!["cli", "unknown"],
        vec!["cli", "query", "unknown", "question"],
        vec!["cli", "query"],
    ] {
        assert!(!Command::new(env!("CARGO_BIN_EXE_airust"))
            .args(args)
            .output()
            .unwrap()
            .status
            .success());
    }
}

#[test]
fn stop_rejects_unrelated_processes_even_if_state_identity_matches() {
    let temp = tempfile::tempdir().unwrap();
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
    let identity = Command::new("ps")
        .env("LC_ALL", "C")
        .args([
            "-ww",
            "-p",
            &child.id().to_string(),
            "-o",
            "lstart=",
            "-o",
            "comm=",
        ])
        .output()
        .unwrap();
    let state = serde_json::json!({
        "pid": child.id(), "executable": env!("CARGO_BIN_EXE_airust"),
        "identity": String::from_utf8_lossy(&identity.stdout).trim()
    });
    fs::write(
        temp.path().join("server.json"),
        serde_json::to_vec(&state).unwrap(),
    )
    .unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_airust"))
        .arg("stop")
        .env("AIRUST_RUNTIME_DIR", temp.path())
        .output()
        .unwrap();
    let still_running = child.try_wait().unwrap().is_none();
    let _ = child.kill();
    let _ = child.wait();
    assert!(!result.status.success());
    assert!(still_running, "stop must not signal an unrelated process");
}

#[cfg(unix)]
#[test]
fn stop_rejects_symlinked_runtime_state() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().join("target");
    fs::write(&target, "must remain intact").unwrap();
    symlink(&target, temp.path().join("server.json")).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_airust"))
        .arg("stop")
        .env("AIRUST_RUNTIME_DIR", temp.path())
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read_to_string(target).unwrap(), "must remain intact");
}

#[test]
fn merge_can_explicitly_export_embedded_knowledge_without_a_source_directory() {
    let temp = tempfile::tempdir().unwrap();
    let output = temp.path().join("examples.json");
    let result = Command::new(env!("CARGO_BIN_EXE_merge_kb"))
        .args(["--include-embedded", "--output", output.to_str().unwrap()])
        .current_dir(temp.path())
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!airust::KnowledgeBase::load(output)
        .unwrap()
        .get_examples()
        .is_empty());
    let missing_value = Command::new(env!("CARGO_BIN_EXE_merge_kb"))
        .args(["--output", "--include-embedded"])
        .current_dir(temp.path())
        .output()
        .unwrap();
    assert!(!missing_value.status.success());
    assert!(!temp.path().join("--include-embedded").exists());
}

#[cfg(feature = "web")]
#[test]
fn web_startup_rejects_invalid_security_configuration_before_creating_runtime_state() {
    for (bind, token) in [
        ("0.0.0.0", None),
        ("127.0.0.1", Some("short")),
        ("not-an-ip-address", None),
    ] {
        for detached in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let runtime = temp.path().join("runtime");
            let mut command = Command::new(env!("CARGO_BIN_EXE_airust"));
            command
                .current_dir(temp.path())
                .env("AIRUST_RUNTIME_DIR", &runtime)
                .env("AIRUST_BIND_ADDR", bind)
                .env_remove("AIRUST_API_TOKEN")
                .env_remove("AIRUST_ALLOWED_HOSTS");
            if let Some(token) = token {
                command.env("AIRUST_API_TOKEN", token);
            }
            if detached {
                command.arg("-d");
            }
            let output = command.output().unwrap();
            assert!(!output.status.success(), "bind={bind}, detached={detached}");
            assert!(!output.stderr.is_empty());
            assert!(
                !runtime.exists(),
                "Rejected configuration must not create runtime state"
            );
            assert!(!temp.path().join("airust.db").exists());
        }
    }
}
