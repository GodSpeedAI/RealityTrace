#!/usr/bin/env bash
#
# Test of the release identity step of .github/workflows/package.yml.
#
# A pull request only runs that step as a candidate build, with no tag. The
# release branch (a tag whose commit must be the one under build, and whose name
# must be the CLI version) runs for the first time on a real release, where a
# mistake costs a release without binaries (#17, 2026-12-21).
#
# The step script of each packaging job is extracted from the workflow and run
# in a small git repository against the real packaging/version.sh: a release on
# the tagged commit, a candidate, and every refusal. If the step moves or is
# renamed (id: version), the test fails closed.
#
# Usage: scripts/tests/package-identity-step.test.sh [<workflow.yml>]
set -euo pipefail

REPO_ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
WORKFLOW=${1:-"$REPO_ROOT/.github/workflows/package.yml"}

failures=0
checks=0

check() { # check <description> <expected> <actual>
  checks=$((checks + 1))
  if [[ "$2" == "$3" ]]; then
    echo "ok: $1"
  else
    echo "FAIL: $1 (expected '$2', got '$3')"
    failures=$((failures + 1))
  fi
}

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/steps" "$WORK/repo"

echo "==> Identity steps of package.yml, extracted from $WORKFLOW"
python3 - "$WORKFLOW" "$WORK/steps" <<'PY'
import sys
import yaml

doc = yaml.safe_load(open(sys.argv[1]))
for job in ("linux", "macos", "windows"):
    steps = [step for step in doc["jobs"][job]["steps"] if step.get("id") == "version"]
    if len(steps) != 1:
        sys.exit("the %s job no longer has exactly one step with id: version" % job)
    with open("%s/%s.sh" % (sys.argv[2], job), "w") as handle:
        handle.write(steps[0]["run"])
print("linux, macos, windows")
PY

# The scripts come from the workflow: a syntax error is not a refusal. Checked
# here, where a failure stops the test; inside `if run_identity` it would not.
for script in "$WORK/steps"/*.sh; do
  bash -n "$script"
done

# A repository with a released 9.9.9, a later 10.0.0, and the tags to refuse.
(
  cd "$WORK/repo"
  git init -q
  git config user.email test@example.invalid
  git config user.name test
  mkdir -p sxr-cli packaging
  cp "$REPO_ROOT/packaging/version.sh" packaging/version.sh
  echo 'version = "9.9.9"' > sxr-cli/Cargo.toml
  git add -A
  git commit -qm "release 9.9.9"
  git tag realitytrace-v9.9.9
  git tag realitytrace-v10.0.0
  echo 'version = "10.0.0"' > sxr-cli/Cargo.toml
  git commit -qam "next release"
  git tag v10.0.0
  git tag sxr-core-v10.0.0
)
RELEASE_COMMIT=$(git -C "$WORK/repo" rev-list -n 1 realitytrace-v9.9.9)
NEXT_COMMIT=$(git -C "$WORK/repo" rev-parse HEAD)

# run_identity <script> <commit> <TAG> <REQUESTED>; the step's output and log
# land in $WORK/out and $WORK/log.
run_identity() {
  : > "$WORK/out"
  (
    cd "$WORK/repo"
    git checkout -q --detach "$2"
    TAG="$3" REQUESTED="$4" GITHUB_OUTPUT="$WORK/out" bash -euo pipefail "$1"
  ) > "$WORK/log" 2>&1
}

# expect_identity <description> <script> <commit> <TAG> <REQUESTED> <pass|refused> <version when pass>
expect_identity() {
  local got=refused
  if run_identity "$2" "$3" "$4" "$5"; then
    got=pass
  fi
  check "$1 ($6)" "$6" "$got"
  if [[ "$6" == pass && "$got" == pass ]]; then
    check "$1 reads the CLI version" "version=$7" "$(cat "$WORK/out")"
  fi
}

for job in linux macos windows; do
  script="$WORK/steps/$job.sh"
  echo "==> $job: a release on the tagged commit"
  expect_identity "a release builds" "$script" "$RELEASE_COMMIT" realitytrace-v9.9.9 "" pass 9.9.9
  expect_identity "the requested version may name the tag" "$script" "$RELEASE_COMMIT" realitytrace-v9.9.9 realitytrace-v9.9.9 pass 9.9.9
  echo "==> $job: a candidate"
  expect_identity "a candidate builds without a tag" "$script" "$NEXT_COMMIT" "" "" pass 10.0.0
  echo "==> $job: refusals"
  expect_identity "a commit that is not the tagged one" "$script" "$NEXT_COMMIT" realitytrace-v9.9.9 "" refused ""
  expect_identity "a tag that points at another commit" "$script" "$NEXT_COMMIT" realitytrace-v10.0.0 "" refused ""
  expect_identity "a bare v<version> tag" "$script" "$NEXT_COMMIT" v10.0.0 "" refused ""
  expect_identity "another component's tag" "$script" "$NEXT_COMMIT" sxr-core-v10.0.0 "" refused ""
  expect_identity "a name that is not a tag" "$script" "$NEXT_COMMIT" main "" refused ""
  expect_identity "a requested version that is not the CLI version" "$script" "$RELEASE_COMMIT" realitytrace-v9.9.9 10.0.0 refused ""
done

echo
if ((failures == 0)); then
  echo "ALL $checks CHECKS PASSED"
else
  echo "$failures of $checks CHECKS FAILED"
fi
exit "$failures"
