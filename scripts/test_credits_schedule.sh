#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/credits_schedule.sh"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo"
git init -q
commit() {
  git -c user.name=Test -c user.email=test@example.invalid commit --allow-empty --no-gpg-sign -qm test
}
commit
CURRENT_PENDING=0
credits_due stamp
echo "invalid" > stamp
credits_due stamp
echo "$(git rev-parse HEAD) 0" > stamp
for i in 1 2 3 4; do
  commit
  if credits_due stamp; then exit 1; fi
done
CURRENT_PENDING=1
credits_due stamp
echo "$(git rev-parse HEAD) 1" > stamp
for i in 1 2 3 4; do
  commit
  if credits_due stamp; then exit 1; fi
done
commit
credits_due stamp
CURRENT_PENDING=0
if credits_due stamp; then exit 1; fi
commit
credits_due stamp
echo 'Credits cadence passed for clean and pre-commit runs.'
