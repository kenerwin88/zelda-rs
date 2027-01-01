# Sourced by verify_fidelity.sh. Count a pre-commit working tree as one batch.
# Missing or unrelated history always requires a continuous replay.
credits_due() {
  local stamp="$1" last pending distance
  [[ -f "$stamp" ]] || return 0
  read -r last pending < "$stamp" || return 0
  [[ "$last" =~ ^[0-9a-f]{40}$ && "$pending" =~ ^[01]$ ]] || return 0
  git merge-base --is-ancestor "$last" HEAD || return 0
  distance=$(git rev-list --first-parent --count "$last..HEAD") || return 0
  (( distance + CURRENT_PENDING - pending >= 5 ))
}
