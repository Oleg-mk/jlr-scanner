# Which tree the Rust steps check. Sourced by scripts/preflight-workspace.sh
# and scripts/preflight-shell.sh inside their container, and leaves the shell
# standing in that tree.
#
# By default a fresh clone of the commit, made the way a Windows checkout
# makes one: every text file with CRLF but those .gitattributes pins. On
# 2026-12-19 a release tag failed its build on a test that looked for two
# lines of a fixture: the build's checkout ended lines differently. The check
# before the push had run in the working folder, whose lines ended the way
# the test liked, and passed. A fresh clone is also the commit and nothing
# else: a file that was never committed cannot make a test pass here.
#
# PREFLIGHT_TREE=working checks the working folder as it stands instead; a
# run like that is for looking, and writes no mark (scripts/preflight.ps1).
if [ "${PREFLIGHT_TREE:-clone}" = working ]; then
  cd /w
  echo "--- the working folder as it stands ---"
else
  command -v git >/dev/null 2>&1 || {
    apt-get update -qq >/dev/null
    apt-get install -y -qq git >/dev/null
  }
  # The folder is the host's, and git asks to be told that it may be read.
  git config --global --add safe.directory /w
  git config --global --add safe.directory /w/.git
  rm -rf /tmp/commit
  git clone -q --no-hardlinks -c core.autocrlf=true /w /tmp/commit
  cd /tmp/commit
  echo "--- a fresh clone of $(git rev-parse --short HEAD), its lines ended as a Windows checkout ends them ---"
fi
