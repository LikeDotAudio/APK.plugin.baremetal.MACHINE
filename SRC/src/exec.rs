// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! Run one allow-listed argv: no shell, a timeout, and the tail of what it said.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How much of the output an answer carries. The answer is a retained bus
/// document, not a log; the tail is what says why.
pub const TAIL: usize = 400;

/// `(exit code, tail of stdout+stderr)`; `Err` when it could not start or ran
/// past `timeout` (and was killed). `tick` is called while waiting, so the
/// runner's stall detection sees a live agent.
pub fn run(
    argv: &[String],
    stdin: Option<&str>,
    env: &[(String, String)],
    timeout: Duration,
    mut tick: impl FnMut(),
) -> Result<(i32, String), String> {
    let (program, args) = argv.split_first().ok_or("empty argv")?;
    let mut child = Command::new(program)
        .args(args)
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        let _ = pipe.write_all(text.as_bytes());
    }
    let mut out = child.stdout.take().expect("piped");
    let mut err = child.stderr.take().expect("piped");
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        let mut e = String::new();
        let _ = err.read_to_string(&mut e);
        s + &e
    });
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if started.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{program} ran past {} s and was killed", timeout.as_secs()));
        }
        tick();
        std::thread::sleep(Duration::from_millis(100));
    };
    let text = reader.join().unwrap_or_default();
    let text = text.trim();
    let tail: String = if text.chars().count() > TAIL {
        let skip = text.chars().count() - TAIL;
        format!("…{}", text.chars().skip(skip).collect::<String>())
    } else {
        text.to_string()
    };
    Ok((status.code().unwrap_or(-1), tail))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn it_runs_without_a_shell() {
        // `;` is an argument to echo, not a command separator.
        let (code, out) = run(&v(&["echo", "a;", "reboot"]), None, &[], Duration::from_secs(5), || {}).unwrap();
        assert_eq!((code, out.as_str()), (0, "a; reboot"));
    }

    #[test]
    fn stdin_and_env_reach_the_child() {
        let (_, out) = run(&v(&["cat"]), Some("hello"), &[], Duration::from_secs(5), || {}).unwrap();
        assert_eq!(out, "hello");
        let (_, out) = run(&v(&["printenv", "APK_T"]), None, &[("APK_T".into(), "x".into())], Duration::from_secs(5), || {}).unwrap();
        assert_eq!(out, "x");
    }

    #[test]
    fn a_hang_is_killed() {
        let r = run(&v(&["sleep", "5"]), None, &[], Duration::from_millis(300), || {});
        assert!(r.unwrap_err().contains("killed"));
    }

    #[test]
    fn a_missing_program_is_an_error() {
        assert!(run(&v(&["apk-no-such-program"]), None, &[], Duration::from_secs(1), || {}).is_err());
    }
}
