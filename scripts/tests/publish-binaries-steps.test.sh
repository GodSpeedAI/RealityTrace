#!/usr/bin/env bash
#
# End-to-end test of the shell steps of the publish-binaries job in
# .github/workflows/release-please.yml.
#
# A pull request never runs that job: it runs when a CLI release was made and
# when binaries are re-attached. Its scripts could therefore only be checked one
# at a time, and a name one step wrote for the next (TAG_COMMIT) was misspelled
# without anything noticing (#17 review, 2026-12-21); under set -u that would
# have stopped every release before the upload.
#
# The step scripts are extracted from the workflow and run in order, not copied,
# so this exercises the code that actually runs on a release. They see what the
# runner gives them (a GITHUB_OUTPUT file per step, a GITHUB_ENV file carried
# from step to step), a fake gh that answers the tag reads and records the one
# write, and fixture packages. If the job's layout changes, the test fails
# closed.
#
# Usage: scripts/tests/publish-binaries-steps.test.sh [<workflow.yml>]
set -euo pipefail

REPO_ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
WORKFLOW=${1:-"$REPO_ROOT/.github/workflows/release-please.yml"}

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
mkdir -p "$WORK/steps" "$WORK/bin"

echo "==> Step scripts of publish-binaries, extracted from $WORKFLOW"
python3 - "$WORKFLOW" "$WORK/steps" <<'PY'
import sys
import yaml

job = yaml.safe_load(open(sys.argv[1]))["jobs"]["publish-binaries"]
# The only condition on a run step this test can follow: the step that applies
# to a re-attach alone. Anything else on a run step is refused, not guessed.
REATTACH_ONLY = "github.event_name == 'workflow_dispatch' && startsWith(github.ref, 'refs/tags/realitytrace-v')"
written = 0
for step in job["steps"]:
    # The failure report runs only after a failure and is not part of the path.
    if "run" not in step or step.get("if") == "failure()":
        continue
    if step.get("if") not in (None, REATTACH_ONLY):
        sys.exit("a run step of publish-binaries has a condition this test does not follow: %r" % step["if"])
    written += 1
    with open("%s/%02d.sh" % (sys.argv[2], written), "w") as handle:
        handle.write(step["run"])
    if step.get("if") == REATTACH_ONLY:
        with open("%s/%02d.reattach" % (sys.argv[2], written), "w") as handle:
            handle.write("only on a re-attach\n")
if written < 7:
    sys.exit("publish-binaries no longer has the seven run steps this test exercises")

# Provenance names a commit. It is attached only on the say-so of the step that
# compared the built commit with the run commit, never by a later run for a
# commit it did not build.
attest = [step for step in job["steps"] if str(step.get("uses", "")).startswith("actions/attest-build-provenance")]
if len(attest) != 1 or attest[0].get("if") != "steps.source.outputs.attest == 'true'":
    sys.exit("the attestation step no longer runs only when the source step says attest")
source = [step for step in job["steps"] if step.get("id") == "source"]
if len(source) != 1 or source[0].get("name") != "Compare the built commit with the run commit":
    sys.exit("the step that decides whether to attest changed")
print("%d run steps; attestation tied to the source step" % written)
PY
for script in "$WORK/steps"/*.sh; do bash -n "$script"; done

# The reads and the one write the job makes. Anything else is a mistake.
# Like gh, an api read applies --jq to its JSON answer.
command -v jq >/dev/null || { echo "this test needs jq" >&2; exit 1; }
cat > "$WORK/bin/gh" <<'FAKE'
#!/usr/bin/env bash
set -euo pipefail
echo "gh $*" >> "$GH_CALLS"
# `gh api --paginate <endpoint>`: the endpoint is what the cases below match.
if [ "${2:-}" = "--paginate" ]; then set -- "$1" "${@:3}"; fi
json=
case "$1 $2" in
  "api repos/$FAKE_REPO/git/ref/tags/$FAKE_TAG")
    [ -n "${FAKE_TYPE:-}" ] || { echo "gh: Not Found (HTTP 404)" >&2; exit 1; }
    json=$(printf '{"object":{"type":"%s","sha":"%s"}}' "$FAKE_TYPE" "$FAKE_SHA") ;;
  "api repos/$FAKE_REPO/git/tags/$FAKE_SHA")
    json=$(printf '{"object":{"sha":"%s"}}' "$FAKE_PEELED") ;;
  "api repos/$FAKE_REPO/actions/workflows/release-please.yml/runs?per_page=100")
    [ -z "${FAKE_RUNS_FAIL:-}" ] || { echo "gh: HTTP 502 (https://api.github.com)" >&2; exit 1; }
    json=$(printf '{"total_count": 1, "workflow_runs": %s}' "$FAKE_RUNS") ;;
  "release upload") [ "$3" = "$FAKE_TAG" ] || { echo "unexpected tag: $3" >&2; exit 2; }; echo "uploaded"; exit 0 ;;
  *) echo "unexpected gh call: $*" >&2; exit 2 ;;
esac
while [ "$#" -gt 0 ]; do
  if [ "$1" = "--jq" ]; then printf '%s' "$json" | jq -r "$2"; exit 0; fi
  shift
done
printf '%s\n' "$json"
FAKE
chmod +x "$WORK/bin/gh"

TAG=realitytrace-v9.9.9
TAG_COMMIT=1111111111111111111111111111111111111111
TAG_OBJECT=2222222222222222222222222222222222222222
LATER_COMMIT=3333333333333333333333333333333333333333
export GITHUB_REPOSITORY=GodSpeedAI/RealityTrace
export RELEASE_TAG=$TAG FAKE_REPO=$GITHUB_REPOSITORY FAKE_TAG=$TAG

make_dist() { # make_dist <dir>: every package, built from the tag's commit
  local d=$1 name os
  mkdir -p "$d/run/dist"
  for name in \
    "realitytrace_9.9.9_amd64.deb" \
    "realitytrace_9.9.9_arm64.deb" \
    "realitytrace-9.9.9-x86_64-unknown-linux-gnu.tar.gz" \
    "realitytrace-9.9.9-aarch64-unknown-linux-gnu.tar.gz" \
    "realitytrace-9.9.9-macos-universal.pkg" \
    "realitytrace-9.9.9-macos-universal.dmg" \
    "realitytrace-9.9.9-x86_64-pc-windows-msvc.zip" \
    "realitytrace-9.9.9-x86_64-pc-windows-msvc-setup.exe"; do
    echo "package: $name" > "$d/run/dist/$name"
  done
  (
    cd "$d/run/dist"
    sha256sum realitytrace_*_amd64.deb realitytrace-*-x86_64-unknown-linux-gnu.tar.gz > SHA256SUMS-linux-amd64
    sha256sum realitytrace_*_arm64.deb realitytrace-*-aarch64-unknown-linux-gnu.tar.gz > SHA256SUMS-linux-arm64
    sha256sum ./*.pkg ./*.dmg > SHA256SUMS-macos
    sha256sum ./*.zip ./*-setup.exe > SHA256SUMS-windows
  )
  for os in linux-amd64 linux-arm64 macos windows; do
    echo "$TAG_COMMIT" > "$d/run/dist/built-from-$os.txt"
  done
}

run_job() { # run_job <dir> <run commit> <tag object type> <tag object sha> <annotated commit> [release|reattach]
  # Sets JOB_RESULT (pass | fail), JOB_FAILED_STEP, JOB_ATTEST and JOB_UPLOADS.
  local d=$1 step out line kind=${6:-release}
  : > "$d/env"
  : > "$d/gh-calls"
  : > "$d/summary"
  JOB_RESULT=pass JOB_FAILED_STEP='' JOB_ATTEST='' JOB_UPLOADS=0
  for step in "$WORK/steps"/*.sh; do
    # A step marked for a re-attach alone is not run for a release.
    [ ! -e "${step%.sh}.reattach" ] || [ "$kind" = reattach ] || continue
    out=$(mktemp)
    (
      cd "$d/run"
      while IFS= read -r line; do export "${line?}"; done < "$d/env"
      export GITHUB_SHA="$2" FAKE_TYPE="$3" FAKE_SHA="$4" FAKE_PEELED="$5"
      export GITHUB_ENV="$d/env" GITHUB_OUTPUT="$out" GH_CALLS="$d/gh-calls" GH_TOKEN=fake-token
      export PATH="$WORK/bin:$PATH"
      # What the workflow hands the re-attach guard: this run's id, and the
      # other runs of the workflow (this one among them).
      export GH_REPO=$GITHUB_REPOSITORY WORKFLOW=release-please.yml RUN_ID=4242
      export GITHUB_STEP_SUMMARY="$d/summary" FAKE_RUNS="${FAKE_RUNS-[]}" FAKE_RUNS_FAIL="${FAKE_RUNS_FAIL:-}"
      bash -euo pipefail "$step"
    ) > "$out.log" 2>&1 || {
      JOB_RESULT=fail JOB_FAILED_STEP=$(basename "$step")
      mv "$out.log" "$d/failed.log"
      rm -f "$out"
      # Counted here too: a step may upload and then fail.
      JOB_UPLOADS=$(grep -c '^gh release upload ' "$d/gh-calls" || true)
      return 0
    }
    if grep -q '^attest=' "$out"; then
      JOB_ATTEST=$(sed -n 's/^attest=//p' "$out")
    fi
    rm -f "$out" "$out.log"
  done
  JOB_UPLOADS=$(grep -c '^gh release upload ' "$d/gh-calls" || true)
}

uploaded_tag() { # uploaded_tag <dir>: the tag the packages were attached to
  sed -n 's/^gh release upload \([^ ]*\) .*/\1/p' "$1/gh-calls" | head -n 1
}

echo "==> A release: the run started from the tag's commit"
d="$WORK/release"
make_dist "$d"
run_job "$d" "$TAG_COMMIT" commit "$TAG_COMMIT" ""
check "every step passes" pass "$JOB_RESULT"
check "provenance is attested" true "$JOB_ATTEST"
check "the packages are attached once" 1 "$JOB_UPLOADS"
check "they are attached to the release tag" "$TAG" "$(uploaded_tag "$d")"

echo "==> A release created by a later run than its own merge"
d="$WORK/later-run"
make_dist "$d"
run_job "$d" "$LATER_COMMIT" commit "$TAG_COMMIT" ""
check "every step passes" pass "$JOB_RESULT"
check "no provenance is attested for the wrong commit" false "$JOB_ATTEST"
check "the packages are attached once" 1 "$JOB_UPLOADS"

echo "==> A re-attach on an annotated tag, alone"
d="$WORK/annotated"
make_dist "$d"
FAKE_RUNS='[{"id": 4242, "status": "in_progress", "event": "workflow_dispatch", "head_branch": "realitytrace-v9.9.9", "html_url": "u/this-run"}]'
run_job "$d" "$TAG_COMMIT" tag "$TAG_OBJECT" "$TAG_COMMIT" reattach
check "every step passes" pass "$JOB_RESULT"
check "provenance is attested" true "$JOB_ATTEST"
check "the packages are attached once" 1 "$JOB_UPLOADS"

echo "==> A re-attach while the run that made the release is still in progress"
d="$WORK/reattach-busy"
make_dist "$d"
FAKE_RUNS='[
 {"id": 4242, "status": "in_progress", "event": "workflow_dispatch", "head_branch": "realitytrace-v9.9.9", "html_url": "u/this-run"},
 {"id": 4241, "status": "in_progress", "event": "push", "head_branch": "main", "html_url": "u/original-run"}
]'
run_job "$d" "$TAG_COMMIT" commit "$TAG_COMMIT" "" reattach
check "the job fails" fail "$JOB_RESULT"
check "it fails before anything is written" 01.sh "$JOB_FAILED_STEP"
check "it names the other run" "u/original-run" "$(head -n 1 "$d/summary" | cut -f4)"
check "nothing is attached" 0 "$JOB_UPLOADS"

echo "==> A re-attach once every other run has finished"
d="$WORK/reattach-alone"
make_dist "$d"
FAKE_RUNS='[
 {"id": 4242, "status": "in_progress", "event": "workflow_dispatch", "head_branch": "realitytrace-v9.9.9", "html_url": "u/this-run"},
 {"id": 4241, "status": "completed", "conclusion": "failure", "event": "push", "head_branch": "main", "html_url": "u/original-run"}
]'
run_job "$d" "$TAG_COMMIT" commit "$TAG_COMMIT" "" reattach
check "every step passes" pass "$JOB_RESULT"
check "provenance is attested" true "$JOB_ATTEST"
check "the packages are attached once" 1 "$JOB_UPLOADS"

echo "==> A re-attach when the other runs cannot be listed"
d="$WORK/reattach-unknown"
make_dist "$d"
FAKE_RUNS_FAIL=1
run_job "$d" "$TAG_COMMIT" commit "$TAG_COMMIT" "" reattach
check "the job fails" fail "$JOB_RESULT"
check "it fails before anything is written" 01.sh "$JOB_FAILED_STEP"
check "nothing is attached" 0 "$JOB_UPLOADS"
unset FAKE_RUNS_FAIL

echo "==> A release is never held back by another run"
d="$WORK/release-busy"
make_dist "$d"
FAKE_RUNS='[{"id": 4241, "status": "in_progress", "event": "push", "head_branch": "main", "html_url": "u/other-run"}]'
run_job "$d" "$TAG_COMMIT" commit "$TAG_COMMIT" ""
check "every step passes" pass "$JOB_RESULT"
check "the re-attach guard did not run" "" "$(cat "$d/summary")"
check "the packages are attached once" 1 "$JOB_UPLOADS"
unset FAKE_RUNS

echo "==> A package built from another commit"
d="$WORK/other-commit"
make_dist "$d"
echo "$LATER_COMMIT" > "$d/run/dist/built-from-linux-arm64.txt"
run_job "$d" "$TAG_COMMIT" commit "$TAG_COMMIT" ""
check "the job fails" fail "$JOB_RESULT"
check "it fails at the built-from check" 02.sh "$JOB_FAILED_STEP"
check "nothing is attached" 0 "$JOB_UPLOADS"

echo "==> A tag that does not exist"
d="$WORK/no-tag"
make_dist "$d"
run_job "$d" "$TAG_COMMIT" "" "$TAG_COMMIT" ""
check "the job fails" fail "$JOB_RESULT"
check "it fails at the built-from check" 02.sh "$JOB_FAILED_STEP"
check "nothing is attached" 0 "$JOB_UPLOADS"

echo "==> A package that does not match its recorded digest"
d="$WORK/digest"
make_dist "$d"
echo "replaced" >> "$d/run/dist/realitytrace-9.9.9-macos-universal.pkg"
run_job "$d" "$TAG_COMMIT" commit "$TAG_COMMIT" ""
check "the job fails" fail "$JOB_RESULT"
check "it fails at the digest check" 03.sh "$JOB_FAILED_STEP"
check "nothing is attached" 0 "$JOB_UPLOADS"

echo "==> A required package missing while its builder's sums no longer list it"
d="$WORK/missing"
make_dist "$d"
rm "$d/run/dist/realitytrace-9.9.9-x86_64-pc-windows-msvc.zip"
(cd "$d/run/dist" && sha256sum ./*-setup.exe > SHA256SUMS-windows)
run_job "$d" "$TAG_COMMIT" commit "$TAG_COMMIT" ""
check "the job fails" fail "$JOB_RESULT"
check "it fails at the required-artifact check" 04.sh "$JOB_FAILED_STEP"
check "nothing is attached" 0 "$JOB_UPLOADS"

echo
if ((failures == 0)); then
  echo "ALL $checks CHECKS PASSED"
else
  echo "$failures of $checks CHECKS FAILED"
fi
exit "$failures"
