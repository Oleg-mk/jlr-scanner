<#
.SYNOPSIS
  Run everything CI runs, in one command, before pushing.

.DESCRIPTION
  On 2026-09-09 a push failed CI on `cargo fmt --check` — a step that was in
  the CI job and in none of the local checks, because the local checks were
  whatever anyone remembered to type. Twice, on two commits, for one missing
  line. This script is that list, so remembering is not part of it.

  It runs, in order and stopping for nothing:

    1. the architecture boundaries;
    2. the lint, tests and build of both windows, ProwlOne's and ProwlOne DX's
       (through path filters, so a rename cannot silently match no project
       again);
    3. the portable Rust crates in Docker — fmt, clippy, tests;
    4. the two Tauri shell crates and the application core they hold
       (ADR-0047) in Docker with GTK and WebKit - clippy, tests, including the
       end-to-end bench test.

  Rust never runs natively on the owner's host, so 3 and 4 need Docker
  Desktop running. -SkipShell leaves out step 4, which is the slow one;
  use it only for a change that cannot touch the shell. -Cpus is how many
  processors a container may take: a container is not a child of the shell
  that starts it, so no limit set on that shell reaches it.

  Steps 3 and 4 check a fresh clone of the commit, its lines ended as a
  Windows checkout ends them (scripts/preflight-tree.sh): the build's own
  checkout is one, and on 2026-12-19 a release tag went red on a test that
  was green in the working folder. -WorkingTree checks the folder as it
  stands instead, for a look before committing. The mark the push waits for
  is written only for a commit: not with -WorkingTree, and not while the
  folder holds changes the commit has not got, because steps 1 and 2 read
  the folder.

.EXAMPLE
  powershell -File scripts/preflight.ps1
  powershell -File scripts/preflight.ps1 -SkipShell
  powershell -File scripts/preflight.ps1 -WorkingTree
#>
param(
  [switch]$SkipShell,
  [switch]$WorkingTree,
  [string]$RegistryVolume = "jlr-cargo-registry",
  [int]$Cpus = 8
)

$repo = Split-Path -Parent $PSScriptRoot
$results = New-Object System.Collections.ArrayList
# The frontend steps name their project by a path relative to where they run:
# started from another folder - a second working copy, 2026-12-09 - they
# checked that folder's frontend instead of this one's. Run from the repository
# the script belongs to.
Set-Location $repo

# pnpm is not always on PATH in a non-interactive shell, and the root scripts
# call pnpm again for the workspace project, so the child needs it too.
$npmDir = Join-Path $env:APPDATA "npm"
if (Test-Path (Join-Path $npmDir "pnpm.cmd")) { $env:PATH = "$npmDir;$env:PATH" }
if (-not (Get-Command pnpm -ErrorAction SilentlyContinue)) {
  Write-Host "pnpm not found on PATH; install it or add its directory" -ForegroundColor Red
  exit 2
}

function Invoke-Step {
  param([string]$Name, [scriptblock]$Body)
  Write-Host ""
  Write-Host "=================== $Name ===================" -ForegroundColor Cyan
  & $Body
  # Said with the failure: on 2026-12-20 a step ended before its first line, and
  # without the number nobody could tell a crash from a refusal.
  $code = $LASTEXITCODE
  $ok = ($code -eq 0)
  [void]$results.Add([pscustomobject]@{ Step = $Name; Result = $(if ($ok) { "ok" } else { "FAILED" }) })
  if (-not $ok) { Write-Host "$Name FAILED, exit code $code" -ForegroundColor Red }
}

# The mark the pre-push hook looks for (scripts/pre-push.ps1): written only at
# the end, only when every step passed; a run that fails leaves none.
$mark = Join-Path $repo ".git/prowlone-preflight-ok"
if (Test-Path $mark) { Remove-Item $mark -Force }
# What the folder holds that the commit has not got: said at the start, so
# that nobody waits five minutes for a run that cannot be a commit's.
$uncommitted = @(git -C $repo status --porcelain)
$tree = if ($WorkingTree) { "working" } else { "clone" }
if ($uncommitted.Count -gt 0 -and -not $WorkingTree) {
  Write-Host "The folder holds $($uncommitted.Count) change(s) the commit has not got: the Rust steps will check the commit, and this run will write no mark." -ForegroundColor Yellow
}

Invoke-Step "architecture boundaries" { node (Join-Path $repo "scripts/check-architecture.mjs") }
foreach ($window in @(@("ProwlOne", "./apps/scanner/frontend"), @("ProwlOne DX", "./apps/dx/frontend"))) {
  $name, $path = $window
  Invoke-Step "$name window: lint"  { pnpm --filter $path lint }
  Invoke-Step "$name window: tests" { pnpm --filter $path test }
  Invoke-Step "$name window: build" { pnpm --filter $path build }
}

Invoke-Step "rust: fmt, clippy, tests" {
  docker run --rm --cpus $Cpus -e "PREFLIGHT_TREE=$tree" -v "${repo}:/w" -w /w -v "${RegistryVolume}:/usr/local/cargo/registry" `
    rust:1.98-slim sh /w/scripts/preflight-workspace.sh
}

if (-not $SkipShell) {
  Invoke-Step "shell crates: clippy, tests" {
    docker run --rm --cpus $Cpus -e "PREFLIGHT_TREE=$tree" -v "${repo}:/w" -w /w -v "${RegistryVolume}:/usr/local/cargo/registry" `
      rust:1.98-bookworm sh /w/scripts/preflight-shell.sh
  }
} else {
  [void]$results.Add([pscustomobject]@{ Step = "shell crates: clippy, tests"; Result = "skipped" })
}

Write-Host ""
Write-Host "=================== preflight ===================" -ForegroundColor Cyan
$results | Format-Table -AutoSize
if ($results | Where-Object { $_.Result -eq "FAILED" }) {
  Write-Host "Not ready to push." -ForegroundColor Red
  exit 1
}
if ($SkipShell) {
  Write-Host "Ready to push, but the shell crate was skipped - the pre-push hook will not accept this run." -ForegroundColor Yellow
} elseif ($WorkingTree) {
  Write-Host "The working folder passed. A push waits for a run on the commit - the pre-push hook will not accept this one." -ForegroundColor Yellow
} elseif ($uncommitted.Count -gt 0) {
  Write-Host "The commit passed, but the folder holds changes it has not got, and the frontend steps read the folder. Commit them and run again - the pre-push hook will not accept this run." -ForegroundColor Yellow
} else {
  (git -C $repo rev-parse HEAD).Trim() | Set-Content -Path $mark -Encoding ascii
  Write-Host "Ready to push." -ForegroundColor Green
}
