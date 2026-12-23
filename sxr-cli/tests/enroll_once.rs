//! One repository at one path has one enrollment (#35), whatever is asked twice.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Home(tempfile::TempDir);

impl Home {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_realitytrace"));
        command
            .args(args)
            .env("XDG_DATA_HOME", self.path("data"))
            .env("XDG_STATE_HOME", self.path("state"));
        command
    }
    fn enroll(&self, repo: &Path) -> Output {
        self.command(&["repo", "enroll", repo.to_str().unwrap(), "--json"])
            .output()
            .unwrap()
    }
    fn enrolled(&self, repo: &Path) -> Value {
        read(&self.enroll(repo))
    }
    fn count(&self) -> usize {
        let list = read(&self.command(&["repo", "list", "--json"]).output().unwrap());
        list["repos"].as_array().unwrap().len()
    }
    /// A repository with one commit, whose content makes its history its own.
    fn repo(&self, content: &str) -> PathBuf {
        let repo = self.path("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q"]);
        std::fs::write(repo.join("a.txt"), content).unwrap();
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-qm", content]);
        repo
    }
}

fn read(output: &Output) -> Value {
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{error}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refusal(output: &Output) -> String {
    assert!(!output.status.success());
    let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    said(&output.stderr) + &said(&output.stdout)
}

fn git(repo: &Path, args: &[&str]) {
    let identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
    let done = Command::new("git")
        .args(identity)
        .args(args)
        .current_dir(repo)
        .status()
        .unwrap();
    assert!(done.success(), "git {args:?}");
}

fn registry(home: &Home, repo_id: &str) -> PathBuf {
    let mut open = vec![home.path("data")];
    while let Some(directory) = open.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else if path.ends_with("registry.json")
                && std::fs::read_to_string(&path).unwrap().contains(repo_id)
            {
                return path;
            }
        }
    }
    panic!("no registry for {repo_id}");
}

#[test]
fn enrolling_again_returns_the_same_enrollment_and_record() {
    let home = Home::new();
    let repo = home.repo("one");
    let first = home.enrolled(&repo);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "more"]);
    assert_eq!(home.enrolled(&repo), first);
    assert_eq!(home.count(), 1);
    let id = first["repo_id"].as_str().unwrap();
    let mut report = home.command(&["ledger", "verify", "--repo", id, "--json"]);
    assert_eq!(read(&report.output().unwrap())["verified_count"], 1);

    let empty = Home::new();
    let bare = empty.path("repo");
    std::fs::create_dir_all(&bare).unwrap();
    git(&bare, &["init", "-q"]);
    let first = empty.enrolled(&bare);
    assert_eq!(empty.enrolled(&bare), first);
}

#[test]
fn another_repository_at_the_path_gets_its_own_and_a_doubtful_one_is_refused() {
    let home = Home::new();
    let repo = home.repo("one");
    let first = home.enrolled(&repo)["repo_id"].clone();
    std::fs::rename(&repo, home.path("moved")).unwrap();
    let second = home.enrolled(&home.repo("two"))["repo_id"].clone();
    assert_ne!(first, second);
    assert_eq!(home.enrolled(&repo)["repo_id"], second);

    // The same first commit and upstream under another origin: this repository, or a fork that took its place?
    let fork = Home::new();
    let repo = fork.repo("one");
    git(
        &repo,
        &[
            "remote",
            "add",
            "upstream",
            "https://example.invalid/up.git",
        ],
    );
    git(
        &repo,
        &["remote", "add", "origin", "https://example.invalid/a.git"],
    );
    let id = fork.enrolled(&repo)["repo_id"]
        .as_str()
        .unwrap()
        .to_string();
    git(
        &repo,
        &[
            "remote",
            "set-url",
            "origin",
            "https://example.invalid/b.git",
        ],
    );
    let said = refusal(&fork.enroll(&repo));
    assert!(said.contains(&id), "{said}");
    assert_eq!(fork.count(), 1);
}

#[test]
fn enrolls_at_the_same_moment_give_one_enrollment() {
    let home = Home::new();
    let repo = home.repo("one");
    let running: Vec<_> = (0..4)
        .map(|_| {
            home.command(&["repo", "enroll", repo.to_str().unwrap(), "--json"])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    let ids: std::collections::BTreeSet<String> = running
        .into_iter()
        .map(|child| read(&child.wait_with_output().unwrap())["repo_id"].to_string())
        .collect();
    assert_eq!(ids.len(), 1);
    assert_eq!(home.count(), 1);
}

#[test]
fn an_enroll_that_stopped_before_its_record_is_completed_and_duplicates_are_named() {
    let home = Home::new();
    let repo = home.repo("one");
    let first = home.enrolled(&repo);
    let id = first["repo_id"].as_str().unwrap();
    let file = registry(&home, id);
    let lose_ledger = || {
        for entry in std::fs::read_dir(file.parent().unwrap()).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name.starts_with("ledger.db") {
                std::fs::remove_file(path).unwrap();
            }
        }
    };
    // A ledger that was there and is gone is not an enroll that stopped: nothing may stand in for it.
    lose_ledger();
    assert!(!home.enroll(&repo).status.success());
    assert!(!file.with_file_name("ledger.db").exists());
    std::fs::write(file.with_file_name("enrolling"), b"").unwrap();
    let completed = home.enrolled(&repo);
    assert_eq!(completed["repo_id"], first["repo_id"]);
    assert_eq!(completed["ledger_position"], first["ledger_position"]);

    // A second enrollment of the same repository, as earlier versions made them.
    let other = "00000000-0000-7000-8000-000000000000";
    let copy = file.parent().unwrap().parent().unwrap().join(other);
    std::fs::create_dir_all(&copy).unwrap();
    let text = std::fs::read_to_string(&file).unwrap().replace(id, other);
    std::fs::write(copy.join("registry.json"), text).unwrap();
    let said = refusal(&home.enroll(&repo));
    assert!(said.contains(id) && said.contains(other), "{said}");
    assert_eq!(home.count(), 2);

    // One that cannot be read may be the one at this path.
    std::fs::write(copy.join("registry.json"), "{").unwrap();
    assert!(!home.enroll(&repo).status.success());
}
