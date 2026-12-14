#!/usr/bin/env bash
set -euo pipefail

[[ $# -eq 3 ]] || { echo "usage: $0 <branch> <pr-title> <pr-body.md>" >&2; exit 2; }
branch=$1
title=$2
body=$3
[[ -f $body ]] || { echo "no such PR body: $body" >&2; exit 2; }

git push origin "HEAD:refs/heads/$branch"
gh pr view "$branch" --json number >/dev/null 2>&1 \
  || gh pr create --base main --head "$branch" --title "$title" --body-file "$body"

head=$(git rev-parse HEAD)
for _ in $(seq 1 40); do
  if [[ -n $(gh run list --branch "$branch" --commit "$head" --workflow ci.yml --json databaseId --jq '.[].databaseId') ]]; then
    break
  fi
  sleep 15
done

if gh pr checks "$branch" --watch --fail-fast; then
  echo "CI passed: $branch $head"
else
  echo "CI failed: $branch $head"
  gh run list --branch "$branch" --commit "$head" --json databaseId,name,conclusion
  exit 1
fi
