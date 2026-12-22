//! The start: only absolute paths, a bounded error text, the line of `pkexec`, the fixed environment.

use fs_lib_system_program::fake::Fake;
use fs_lib_system_program::{Commander, Ended, SystemCommander, run_as_root};

#[test]
fn a_program_that_is_no_absolute_path_is_never_started() {
    assert!(SystemCommander.run("true", &[]).is_err());
    assert!(SystemCommander.run("./true", &[]).is_err());
    let fake = Fake::new(|_, _| Ok(Ended::default()));
    assert!(run_as_root(&fake, "dnf", &["x"]).is_err());
    assert!(fake.run("pkexec", &[]).is_err());
    assert_eq!(fake.calls().len(), 0);
}

// `pkexec` and the path `/usr/bin/some` exist only on Unix: on Windows the path is not absolute and the start is refused (that is the first test's rule).
#[cfg(unix)]
#[test]
fn root_rights_are_asked_through_pkexec_with_the_whole_line() {
    let fake = Fake::new(|_, _| Ok(Ended::new(Some(126), "", "no")));
    let ended = run_as_root(&fake, "/usr/bin/some", &["a", "b c"]).unwrap();
    assert_eq!(ended.code, Some(126));
    let calls = fake.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].program, "/usr/bin/pkexec");
    assert_eq!(calls[0].args, ["/usr/bin/some", "a", "b c"]);
}

#[test]
fn the_error_text_is_the_bounded_end_cut_between_characters() {
    let long = format!("start{}the end\n", "ä".repeat(5000));
    let ended = Ended::new(Some(1), "", &long);
    let text = ended.error_text();
    assert!(text.len() <= 2048 && text.len() > 2040);
    assert!(text.ends_with("the end") && !text.contains("start"));
    assert_eq!(Ended::new(Some(1), "", " boom \n").error_text(), "boom");
}

#[cfg(target_os = "linux")]
#[test]
fn the_exit_code_comes_back_and_the_environment_is_fixed() {
    assert_eq!(
        SystemCommander.run("/usr/bin/true", &[]).unwrap().code,
        Some(0)
    );
    assert_eq!(
        SystemCommander.run("/usr/bin/false", &[]).unwrap().code,
        Some(1)
    );
    let ended = SystemCommander.run("/usr/bin/env", &[]).unwrap();
    let mut lines: Vec<&str> = ended.out.lines().collect();
    lines.sort_unstable();
    assert_eq!(lines, ["LC_ALL=C", "PATH=/usr/sbin:/usr/bin:/sbin:/bin"]);
    let gone = SystemCommander.run("/nowhere/at/all", &[]).unwrap_err();
    assert!(gone.0.starts_with("/nowhere/at/all: "));
}
