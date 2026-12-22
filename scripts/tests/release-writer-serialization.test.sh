#!/usr/bin/env bash
#
# Test of the serialization of a release's binary writers.
#
# The run that creates a release starts on main; re-attaching binaries starts
# from the tag (#17). Keyed by the starting ref, the two never meet in one
# concurrency group, and two uploads interleaved on one GitHub Release would
# leave its SHA256SUMS beside packages it does not list. Both must queue on the
# release's identity, the tag, and a queued writer must never be cancelled.
#
# The concurrency and tag-selection expressions are read from the workflows
# and evaluated for each kind of run. If a job stops declaring concurrency, or
# the lock stops naming the release that is written, the test fails closed.
#
# Usage: scripts/tests/release-writer-serialization.test.sh [<repo root>]
set -euo pipefail

REPO_ROOT=$(cd "${1:-$(dirname "${BASH_SOURCE[0]}")/../..}" && pwd)
RELEASE_WORKFLOW="$REPO_ROOT/.github/workflows/release-please.yml"
PACKAGE_WORKFLOW="$REPO_ROOT/.github/workflows/package.yml"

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

echo "==> One writer per release, read from $(basename "$RELEASE_WORKFLOW") and $(basename "$PACKAGE_WORKFLOW")"

# Each line is one result of one named check, so bash keeps the counting.
python3 - "$RELEASE_WORKFLOW" "$PACKAGE_WORKFLOW" <<'PY' > "$WORK/results"
import re
import sys
import yaml

release = yaml.safe_load(open(sys.argv[1]))
package = yaml.safe_load(open(sys.argv[2]))

PART = re.compile(r"(\$\{\{.*?\}\})")
NAME = re.compile(r"\b(?:true|false)\b|'[^']*'|[A-Za-z_][\w.\-]*")

def fmt(pattern, *args):
    """GitHub's format(): numbered placeholders."""
    return pattern.format(*args)

def as_python(expression, values):
    """The Python form of a GitHub expression, for the operators these workflows use."""
    def name(match):
        text = match.group(0)
        if text == "true":
            return "True"
        if text == "false":
            return "False"
        if text.startswith("'"):
            return repr(text[1:-1])
        if text == "format":
            return "fmt"
        if text in values:
            return repr(values[text])  # a context path: its value in this run
        sys.exit("the release workflows use an expression this test cannot read: %s" % text)
    return NAME.sub(name, expression).replace("&&", " and ").replace("||", " or ")

def value(scalar, values):
    """The text a `${{ }}` field of a workflow takes in a run with these context values."""
    if not isinstance(scalar, str):
        return scalar
    terms = []
    for part in PART.split(scalar.strip()):
        if not part:
            continue
        found = PART.fullmatch(part)
        terms.append("(" + as_python(found.group(0)[3:-2].strip(), values) + ")" if found else repr(part))
    return eval(" + ".join(terms) or "''", {"fmt": fmt, "__builtins__": {}})

TAG = "realitytrace-v9.9.9"
OTHER_TAG = "realitytrace-v10.0.0"
PLANNER = "needs.release-please.outputs."

def run(created, tag, ref_name, ref):
    """The context of one run: what the release planner answered, and the ref the run started from."""
    return {PLANNER + "cli_release_created": created, PLANNER + "tag_name": tag, "github.ref_name": ref_name, "github.ref": ref}

CREATING = run("true", TAG, "main", "refs/heads/main")   # the push to main that creates the release
REATTACHING = run("", "", TAG, "refs/tags/" + TAG)       # started from the tag: no planner, the ref is the tag
ANOTHER = run("true", OTHER_TAG, "main", "refs/heads/main")  # a later release

publish = release["jobs"]["publish-binaries"]
if "concurrency" not in publish:
    # Fail closed, and stop: there is no lock to read.
    print("the writer declares a concurrency lock|yes|no")
    sys.exit(0)
lock = publish["concurrency"]
group = lambda values: value(lock["group"], values)
written = lambda values: value(publish["env"]["RELEASE_TAG"], values)

print("the writer declares a concurrency lock|yes|yes")
print("a queued writer is never cancelled|False|%s" % lock["cancel-in-progress"])
print("the creating run and its re-attach queue on one group|%s|%s" % (group(CREATING), group(REATTACHING)))
print("the group names the release being written (creating run)|%s|%s" % ("release-assets-" + written(CREATING), group(CREATING)))
print("the group names the release being written (re-attach)|%s|%s" % ("release-assets-" + written(REATTACHING), group(REATTACHING)))
print("another release is not held back by this one|%s|different" % ("same" if group(ANOTHER) == group(CREATING) else "different"))

built = release["jobs"]["package-binaries"]
print("the build is asked for the same release as is written|%s|%s" % (written(CREATING), value(built["with"]["tag"], CREATING)))
print("the build is asked for the same release as is written (re-attach)|%s|%s" % (written(REATTACHING), value(built["with"]["tag"], REATTACHING)))

concurrency = package["concurrency"]
def package_run(upload, tag, event, ref):
    return {"inputs.upload": upload, "inputs.tag": tag, "github.event_name": event, "github.ref": ref}
ON_MAIN = package_run(True, TAG, "push", "refs/heads/main")
ON_TAG = package_run(True, TAG, "workflow_dispatch", "refs/tags/" + TAG)
print("one release is not built by two runs at once|%s|%s" % (value(concurrency["group"], ON_MAIN), value(concurrency["group"], ON_TAG)))
print("a release build is never cancelled|False|%s" % value(concurrency["cancel-in-progress"], ON_MAIN))
first = package_run(False, "", "pull_request", "refs/pull/7/merge")
second = package_run(False, "", "workflow_dispatch", "refs/heads/feature")
print("candidate builds still get their own groups|different|%s" % ("different" if value(concurrency["group"], first) != value(concurrency["group"], second) else "same"))
print("a candidate build may still be superseded|True|%s" % value(concurrency["cancel-in-progress"], first))
PY

while IFS='|' read -r what expected actual; do
  check "$what" "$expected" "$actual"
done < "$WORK/results"

echo
if (( failures > 0 )); then
  echo "FAILED: $failures of $checks checks"
  exit 1
fi
echo "ALL $checks CHECKS PASSED"
