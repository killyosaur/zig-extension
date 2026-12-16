//! Debug locator logic: turning a Zig task into a build that leaves a debuggable binary behind,
//! and finding that binary afterwards.
//!
//! Everything here is free of calls into the Zed host so it can be unit tested natively.
//!
//! Zed resolves a debug session in two phases:
//! 1. [`build_template`] receives the task the user picked (e.g. `zig build run`) and returns the
//!    build task Zed should run first.
//! 2. After that build succeeds, [`launch_request`] receives that build task and says which
//!    program to launch.
//!
//! The extension can only read its own work directory, not the user's project, so every build
//! puts its output there (`--prefix` / `-femit-bin`), where phase 2 can look for it.

use zed_extension_api as zed;

/// Prefix of every file or directory the locator creates in the extension's work directory.
pub const ARTIFACT_PREFIX: &str = "zed_zig_debug_";

/// Carries the program's own arguments (those after `--`) from phase 1 to phase 2. The build
/// commands we run cannot take them on the command line (`zig build-exe` rejects `--`).
pub const PROGRAM_ARGS_ENV: &str = "ZED_ZIG_DEBUG_PROGRAM_ARGS";

/// Where and for which platform debug builds are produced.
pub struct BuildContext<'a> {
    /// Absolute path of the extension's work directory, as the host sees it.
    pub work_dir: &'a str,
    /// Unique id for this build's artifacts.
    pub id: &'a str,
    pub windows: bool,
}

impl BuildContext<'_> {
    fn artifact_path(&self, kind: &str, executable: bool) -> String {
        let suffix = if executable && self.windows {
            ".exe"
        } else {
            ""
        };
        format!(
            "{}/{ARTIFACT_PREFIX}{kind}_{}{suffix}",
            self.work_dir.trim_end_matches(['/', '\\']),
            self.id
        )
    }
}

/// Phase 1: the build task to run before debugging `task`, or `None` if it isn't a Zig task we
/// know how to debug.
pub fn build_template(
    task: &zed::TaskTemplate,
    ctx: &BuildContext,
) -> Option<zed::BuildTaskTemplate> {
    if !is_zig_command(&task.command) {
        return None;
    }

    // Zed runs a plain task without quoting its arguments, so the task templates wrap values that
    // may contain spaces (test names, paths) in double quotes. Zed does quote the build task we
    // return, so those quotes have to go or they would end up inside the values.
    let task_args: Vec<String> = task.args.iter().map(|arg| unquote(arg)).collect();
    let (tool_args, program_args) = split_program_args(&task_args);
    let mut args: Vec<String> = Vec::new();

    let label = match tool_args.first().map(String::as_str) {
        Some("build") => {
            let step = tool_args.get(1).map(String::as_str);
            match step {
                // The test step runs the tests inside the build runner and installs nothing.
                // Debugging tests in a build.zig project goes through a step that installs the
                // test binary instead (see examples/build-zon).
                Some("test") => return None,
                // `run` would execute the program right away; install it and let the debugger
                // run it instead.
                Some("run") => {
                    args.extend(["build".to_string(), "install".to_string()]);
                    args.extend(tool_args[2..].iter().cloned());
                }
                _ => args.extend(tool_args.iter().cloned()),
            }
            args.push("--prefix".into());
            args.push(ctx.artifact_path("build", false));
            "zig build (debug)"
        }
        Some("test") => {
            args.extend(tool_args.iter().cloned());
            args.push("--test-no-exec".into());
            args.push(format!("-femit-bin={}", ctx.artifact_path("test", true)));
            "zig test --test-no-exec"
        }
        Some("run") => {
            // `zig run` builds into the cache and executes immediately, leaving nothing to launch.
            args.push("build-exe".into());
            args.extend(tool_args[1..].iter().cloned());
            args.push(format!("-femit-bin={}", ctx.artifact_path("run", true)));
            "zig build-exe"
        }
        _ => return None,
    };

    let mut env = task.env.clone();
    if !program_args.is_empty() {
        env.push((
            PROGRAM_ARGS_ENV.into(),
            zed::serde_json::to_string(program_args).ok()?,
        ));
    }

    Some(zed::BuildTaskTemplate {
        label: label.into(),
        command: task.command.clone(),
        args,
        env,
        cwd: task.cwd.clone(),
    })
}

/// Phase 2: what to launch once `build_task` (normally produced by [`build_template`]) has run.
///
/// `list_dir` returns the file names in a directory, or `None` if it cannot be read.
pub fn launch_request(
    build_task: zed::TaskTemplate,
    windows: bool,
    list_dir: impl Fn(&str) -> Option<Vec<String>>,
) -> Result<zed::LaunchRequest, String> {
    let mut program_args = Vec::new();
    let mut envs = Vec::new();
    for (key, value) in build_task.env {
        if key == PROGRAM_ARGS_ENV {
            program_args = zed::serde_json::from_str(&value)
                .map_err(|e| format!("invalid {PROGRAM_ARGS_ENV}: {e}"))?;
        } else {
            envs.push((key, value));
        }
    }

    let program = match build_task.args.first().map(String::as_str) {
        Some("build") => match option_value(&build_task.args, &["--prefix", "-p"]) {
            Some(prefix) => {
                let bin_dir = format!("{}/bin", prefix.trim_end_matches(['/', '\\']));
                let files = list_dir(&bin_dir).ok_or_else(|| {
                    format!("`zig build` did not install anything into {bin_dir}")
                })?;
                let preferred = build_task.cwd.as_deref().and_then(last_path_component);
                let exe = pick_executable(&files, windows, preferred)?;
                format!("{bin_dir}/{exe}")
            }
            // A build task we did not create (e.g. from debug.json without a `program`):
            // assume a `zig init` layout where the binary is named after the project folder.
            None => {
                let cwd = build_task.cwd.as_deref().ok_or(
                    "Cannot locate the program: the build task has no working directory. \
                     Set `program` in .zed/debug.json.",
                )?;
                let name = last_path_component(cwd).ok_or("Failed to get project name")?;
                let suffix = if windows { ".exe" } else { "" };
                format!(
                    "{}/zig-out/bin/{name}{suffix}",
                    cwd.trim_end_matches(['/', '\\'])
                )
            }
        },
        Some("test" | "build-exe") => build_task
            .args
            .iter()
            .rev()
            .find_map(|arg| arg.strip_prefix("-femit-bin="))
            .filter(|path| !path.is_empty())
            .ok_or("Expected binary path in -femit-bin=")?
            .to_string(),
        _ => return Err("Unsupported build task".into()),
    };

    Ok(zed::LaunchRequest {
        program,
        cwd: build_task.cwd,
        args: program_args,
        envs,
    })
}

/// Picks the executable among the files `zig build` installed into `bin/`.
fn pick_executable(
    files: &[String],
    windows: bool,
    preferred: Option<&str>,
) -> Result<String, String> {
    let mut candidates: Vec<&String> = files
        .iter()
        .filter(|f| is_executable_name(f, windows))
        .collect();
    candidates.sort();

    match candidates.as_slice() {
        [] => Err(
            "The build installed no executable. Debug a step that installs one, or set `program` \
             in .zed/debug.json."
                .into(),
        ),
        [only] => Ok((*only).clone()),
        many => preferred
            .and_then(|name| many.iter().find(|f| file_stem(f) == name))
            .map(|f| (*f).clone())
            .ok_or_else(|| {
                format!(
                    "The build installed several executables ({}); debug a step that installs \
                     only one, or set `program` in .zed/debug.json.",
                    many.iter()
                        .map(|f| f.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }),
    }
}

fn is_executable_name(name: &str, windows: bool) -> bool {
    let lower = name.to_ascii_lowercase();
    if windows {
        return lower.ends_with(".exe");
    }
    const NOT_EXECUTABLE: &[&str] = &[
        ".pdb", ".a", ".o", ".lib", ".dll", ".dylib", ".dsym", ".wasm",
    ];
    !NOT_EXECUTABLE.iter().any(|ext| lower.ends_with(ext)) && !lower.contains(".so")
}

fn file_stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// Last component of a path in either separator style (the extension runs as WASM, where
/// `std::path` does not understand Windows paths).
fn last_path_component(path: &str) -> Option<&str> {
    path.trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .filter(|name| !name.is_empty())
}

fn is_zig_command(command: &str) -> bool {
    last_path_component(command)
        .is_some_and(|name| name == "zig" || name.eq_ignore_ascii_case("zig.exe"))
}

/// Splits `args` at the first `--` into the Zig command's arguments and the program's.
/// `"a b"` → `a b`. Anything not wrapped in a pair of double quotes is returned unchanged.
fn unquote(arg: &str) -> String {
    match arg.strip_prefix('"').and_then(|a| a.strip_suffix('"')) {
        Some(inner) => inner.to_string(),
        None => arg.to_string(),
    }
}

fn split_program_args(args: &[String]) -> (&[String], &[String]) {
    match args.iter().position(|arg| arg == "--") {
        Some(i) => (&args[..i], &args[i + 1..]),
        None => (args, &[]),
    }
}

/// The value following the last occurrence of any of `names`.
fn option_value<'a>(args: &'a [String], names: &[&str]) -> Option<&'a str> {
    args.windows(2)
        .rev()
        .find(|pair| names.contains(&pair[0].as_str()))
        .map(|pair| pair[1].as_str())
}

/// True if a work-directory entry was created by the locator, including by older versions.
pub fn is_artifact_name(name: &str) -> bool {
    name.starts_with(ARTIFACT_PREFIX) || name.starts_with("zig_test_")
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: &str = "C:/Users/me/AppData/Local/Zed/extensions/work/zig";

    fn ctx(windows: bool) -> BuildContext<'static> {
        BuildContext {
            work_dir: WORK,
            id: "ID",
            windows,
        }
    }

    fn task(args: &[&str], cwd: Option<&str>) -> zed::TaskTemplate {
        zed::TaskTemplate {
            label: "task".into(),
            command: "zig".into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            env: vec![("FOO".into(), "bar".into())],
            cwd: cwd.map(Into::into),
        }
    }

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn build_run_installs_into_work_dir_and_keeps_program_args() {
        let t = task(
            &["build", "run", "-Doptimize=Debug", "--", "--name", "a b"],
            Some("D:/proj/src"),
        );
        let b = build_template(&t, &ctx(true)).unwrap();
        assert_eq!(
            b.args,
            strings(&[
                "build",
                "install",
                "-Doptimize=Debug",
                "--prefix",
                &format!("{WORK}/zed_zig_debug_build_ID")
            ])
        );
        assert_eq!(b.cwd.as_deref(), Some("D:/proj/src"));
        assert!(b
            .env
            .contains(&(PROGRAM_ARGS_ENV.into(), r#"["--name","a b"]"#.into())));

        let files = strings(&["greeter.exe", "greeter.pdb"]);
        let launch = launch_request(b, true, |dir| {
            assert_eq!(dir, format!("{WORK}/zed_zig_debug_build_ID/bin"));
            Some(files.clone())
        })
        .unwrap();
        assert_eq!(
            launch.program,
            format!("{WORK}/zed_zig_debug_build_ID/bin/greeter.exe")
        );
        assert_eq!(launch.args, strings(&["--name", "a b"]));
        assert_eq!(launch.envs, vec![("FOO".to_string(), "bar".to_string())]);
        assert_eq!(launch.cwd.as_deref(), Some("D:/proj/src"));
    }

    #[test]
    fn build_custom_step_is_kept() {
        let t = task(&["build", "install-tests", "-Dtest-filter=fib of"], None);
        let b = build_template(&t, &ctx(false)).unwrap();
        assert_eq!(
            b.args,
            strings(&[
                "build",
                "install-tests",
                "-Dtest-filter=fib of",
                "--prefix",
                &format!("{WORK}/zed_zig_debug_build_ID")
            ])
        );
        let launch = launch_request(b, false, |_| Some(strings(&["stats-tests"]))).unwrap();
        assert_eq!(
            launch.program,
            format!("{WORK}/zed_zig_debug_build_ID/bin/stats-tests")
        );
        assert!(launch.args.is_empty());
    }

    #[test]
    fn build_test_step_is_not_debuggable() {
        assert!(build_template(&task(&["build", "test"], None), &ctx(true)).is_none());
        assert!(build_template(
            &task(&["build", "test", "--summary", "all"], None),
            &ctx(true)
        )
        .is_none());
    }

    #[test]
    fn build_step_runnable_keeps_summary_and_finds_binary() {
        // The task bound to `b.step("compile-test", ...)` runnables in build.zig.
        let t = task(
            &["build", "compile-test", "--summary", "all"],
            Some("D:/p/sub"),
        );
        let b = build_template(&t, &ctx(true)).unwrap();
        let prefix = format!("{WORK}/zed_zig_debug_build_ID");
        assert_eq!(
            b.args,
            strings(&[
                "build",
                "compile-test",
                "--summary",
                "all",
                "--prefix",
                &prefix
            ])
        );
        let launch = launch_request(b, true, |_| Some(strings(&["test.exe", "test.pdb"]))).unwrap();
        assert_eq!(launch.program, format!("{prefix}/bin/test.exe"));
    }

    #[test]
    fn non_zig_commands_are_ignored() {
        let mut t = task(&["build"], None);
        t.command = "cargo".into();
        assert!(build_template(&t, &ctx(true)).is_none());
        t.command = r"D:\tools\zig-dev\zig.exe".into();
        assert!(build_template(&t, &ctx(true)).is_some());
    }

    #[test]
    fn zig_test_emits_binary() {
        let t = task(
            &[
                "test",
                "D:/p/hello.zig",
                "--test-filter",
                "fib of small numbers",
            ],
            None,
        );
        let b = build_template(&t, &ctx(true)).unwrap();
        let exe = format!("{WORK}/zed_zig_debug_test_ID.exe");
        assert_eq!(
            b.args,
            strings(&[
                "test",
                "D:/p/hello.zig",
                "--test-filter",
                "fib of small numbers",
                "--test-no-exec",
                &format!("-femit-bin={exe}")
            ])
        );
        let launch = launch_request(b, true, |_| None).unwrap();
        assert_eq!(launch.program, exe);
    }

    #[test]
    fn quotes_from_task_templates_are_removed() {
        // What languages/zig/tasks.json produces for a test with spaces in its name and path.
        let t = task(
            &[
                "test",
                "\"D:/my proj/graph.zig\"",
                "--test-filter",
                "\"Add Edge to Graph\"",
            ],
            None,
        );
        let b = build_template(&t, &ctx(true)).unwrap();
        assert_eq!(
            b.args[..4],
            strings(&[
                "test",
                "D:/my proj/graph.zig",
                "--test-filter",
                "Add Edge to Graph"
            ])
        );

        let t = task(&["run", "\"D:/my proj/a.zig\"", "--", "\"x y\"", "z"], None);
        let b = build_template(&t, &ctx(true)).unwrap();
        assert_eq!(b.args[..2], strings(&["build-exe", "D:/my proj/a.zig"]));
        let launch = launch_request(b, true, |_| None).unwrap();
        assert_eq!(launch.args, strings(&["x y", "z"]));

        assert_eq!(unquote("\""), "\"");
        assert_eq!(unquote("a\"b\""), "a\"b\"");
    }

    #[test]
    fn zig_run_becomes_build_exe() {
        let t = task(
            &["run", "D:/p/hello.zig", "-OReleaseSafe", "--", "12"],
            None,
        );
        let b = build_template(&t, &ctx(false)).unwrap();
        let exe = format!("{WORK}/zed_zig_debug_run_ID");
        assert_eq!(
            b.args,
            strings(&[
                "build-exe",
                "D:/p/hello.zig",
                "-OReleaseSafe",
                &format!("-femit-bin={exe}")
            ])
        );
        let launch = launch_request(b, false, |_| None).unwrap();
        assert_eq!(launch.program, exe);
        assert_eq!(launch.args, strings(&["12"]));
    }

    #[test]
    fn several_executables_prefer_project_name() {
        let files = strings(&["tool.exe", "app.exe", "app.pdb"]);
        assert_eq!(
            pick_executable(&files, true, Some("app")).unwrap(),
            "app.exe"
        );
        assert!(pick_executable(&files, true, Some("other")).is_err());
        assert!(pick_executable(&strings(&["x.pdb"]), true, None).is_err());
        assert_eq!(
            pick_executable(&strings(&["app", "libapp.so.1", "libx.a"]), false, None).unwrap(),
            "app"
        );
    }

    #[test]
    fn foreign_build_task_falls_back_to_project_folder_name() {
        let launch =
            launch_request(task(&["build"], Some(r"D:\Code\myproj")), true, |_| None).unwrap();
        assert_eq!(launch.program, r"D:\Code\myproj/zig-out/bin/myproj.exe");
    }

    #[test]
    fn artifact_names() {
        assert!(is_artifact_name("zed_zig_debug_build_123"));
        assert!(is_artifact_name("zig_test_abc.exe"));
        assert!(!is_artifact_name("zls-0.15.0"));
    }
}
