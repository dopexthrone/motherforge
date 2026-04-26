#!/usr/bin/env bash
set -euo pipefail

usage() {
  echo "usage: scripts/start-task.sh <short-task-name> [goal]" >&2
}

if [[ $# -lt 1 ]]; then
  usage
  exit 2
fi

task_name="$1"
goal="${2:-}"

if [[ ! "$task_name" =~ ^[a-z0-9][a-z0-9-]*$ ]]; then
  echo "Task name must be lowercase kebab-case: $task_name" >&2
  exit 2
fi

repo_root="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [[ -z "$repo_root" ]]; then
  echo "Not inside a git repository." >&2
  exit 1
fi

cd "$repo_root"

if ! git rev-parse --verify HEAD >/dev/null 2>&1; then
  echo "No baseline commit exists. Commit the current verified baseline first." >&2
  exit 1
fi

if [[ -n "$(git status --porcelain)" ]]; then
  echo "Current checkout is dirty. Commit, stash, or move to a clean worktree first." >&2
  git status --short
  exit 1
fi

branch="codex/$task_name"
worktree_root="$(dirname "$repo_root")/motherforge-worktrees"
worktree_path="$worktree_root/$task_name"

if git show-ref --verify --quiet "refs/heads/$branch"; then
  echo "Branch already exists: $branch" >&2
  exit 1
fi

if [[ -e "$worktree_path" ]]; then
  echo "Worktree path already exists: $worktree_path" >&2
  exit 1
fi

mkdir -p "$worktree_root"
git worktree add -b "$branch" "$worktree_path" HEAD

mkdir -p "$worktree_path/.codex/tasks"
manifest="$worktree_path/.codex/tasks/$task_name.md"
cat > "$manifest" <<EOF
# Task Manifest

Branch: $branch
Worktree: $worktree_path
Goal: ${goal:-TBD}

## Owned Files
- TBD

## Forbidden Files
- secrets
- production config
- deployment, DNS, billing, payment, or public messaging surfaces

## Testbench
- Positive path: TBD
- Failure class: TBD
- Proof output: TBD

## Verification
- ./scripts/final-verify.sh

## Admission Report
- reports/tasks/$task_name.md
EOF

echo "TASK_WORKTREE_CREATED"
echo "branch=$branch"
echo "worktree=$worktree_path"
echo "manifest=$manifest"
