#!/usr/bin/env bash
set -euo pipefail

repo_root="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [[ -z "$repo_root" ]]; then
  echo "Not inside a git repository." >&2
  exit 1
fi

cd "$repo_root"

branch="$(git branch --show-current)"
if [[ ! "$branch" =~ ^codex/.+ ]]; then
  echo "Task admission must run on a codex/<task> branch. Current branch: $branch" >&2
  exit 1
fi

task_slug="${branch#codex/}"
manifest=".codex/tasks/$task_slug.md"
report="reports/tasks/$task_slug.md"

if [[ ! -f "$manifest" ]]; then
  echo "Missing task manifest: $manifest" >&2
  exit 1
fi

if [[ ! -f "$report" ]]; then
  echo "Missing task report: $report" >&2
  echo "Use docs/task-report-template.md as the report shape." >&2
  exit 1
fi

if rg --no-ignore -n "(SECRET|TOKEN|PASSWORD|API_KEY|BEGIN PRIVATE KEY)" --glob '!target/**' --glob '!intake/**' --glob '!scripts/admit-task.sh' . >/tmp/motherforge-secret-scan.txt; then
  echo "Potential secret-like text found. Review before admission:" >&2
  cat /tmp/motherforge-secret-scan.txt >&2
  exit 1
fi

./scripts/final-verify.sh

required_markers=(
  "## Goal"
  "## Changed Files"
  "## Commands Run"
  "## Validation Result"
  "## Forbidden Surface Check"
  "## Known Gaps"
  "## Carrying Forward"
)

for marker in "${required_markers[@]}"; do
  if ! rg -q "$marker" "$report"; then
    echo "Task report is missing marker: $marker" >&2
    exit 1
  fi
done

echo "TASK_ADMISSION_PASS"
echo "branch=$branch"
echo "manifest=$manifest"
echo "report=$report"
