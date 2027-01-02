#!/usr/bin/env bash
# The merge gates, the same locally and in CI. Stops at the first failure; a
# missing tool is a failure.
#   scripts/gates.sh                  all gates
#   scripts/gates.sh frontend rust    only the named groups
#   Not part of the gates (Windows only, launches the debug app):
#   (cd apps/desktop && pnpm tauri build --debug --no-bundle && node tests/render-check.mjs)
#   CARGO_SCOPE="-p tabula-desktop" scripts/gates.sh   narrow format, Clippy and tests while iterating
set -euo pipefail
cd "$(dirname "$0")/.."
read -r -a scope <<<"${CARGO_SCOPE:---workspace}"
read -r -a fmt_scope <<<"${CARGO_SCOPE:---all}"

need() {
  for tool in "$@"; do
    command -v "$tool" >/dev/null 2>&1 || { echo "gates: missing tool: $tool" >&2; exit 1; }
  done
}
step() { echo "== $*"; "$@"; }

secrets() {
  need git gitleaks
  step gitleaks git --redact --no-banner
  # not yet committed work
  step gitleaks git --pre-commit --redact --no-banner
  step gitleaks git --pre-commit --staged --redact --no-banner
  # new files that git does not track yet (ignored ones stay out)
  untracked=$(mktemp -d)
  trap 'rm -rf "$untracked"' EXIT
  git ls-files -z --others --exclude-standard | tar --null -T - -cf - | tar -xf - -C "$untracked"
  step gitleaks dir "$untracked" --redact --no-banner
}

# Before rust: Tauri's build needs apps/desktop/build to exist.
frontend() {
  need node pnpm
  step pnpm install --frozen-lockfile
  step pnpm lint
  step pnpm check
  step node --test apps/desktop/tests/*.test.ts
  step pnpm build
}

rust() {
  need cargo
  mkdir -p apps/desktop/build
  step cargo fmt "${fmt_scope[@]}" -- --check
  step cargo clippy --locked "${scope[@]}" --all-targets -- -D warnings
  step cargo test --locked "${scope[@]}"
}

licences() {
  need git node pnpm cargo cargo-deny
  step node scripts/check-deps.mjs
  step cargo deny check
  step cargo deny --manifest-path crates/tabula-core/Cargo.toml --config deny-core.toml check licenses bans
  step cargo deny --manifest-path crates/tabula-school/Cargo.toml --config deny-core.toml check licenses bans
  step pnpm audit --audit-level moderate # fails too when the registry cannot be reached
}

groups=("$@")
[ ${#groups[@]} -gt 0 ] || groups=(secrets frontend rust licences)
for group in "${groups[@]}"; do
  case "$group" in
    secrets | frontend | rust | licences) "$group" ;;
    *) echo "gates: unknown group: $group" >&2; exit 2 ;;
  esac
done
echo "gates: passed (${groups[*]})"
