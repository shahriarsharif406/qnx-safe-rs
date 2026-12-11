#!/usr/bin/env bash
# Installs QNX SDP 8.0 headless (Linux / GitHub Codespace).
# Prereq: QNX Software Center installed (default ~/qnxinstall/qnxsoftwarecenter),
#         free myQNX license accepted + deployed to your own account.
set -euo pipefail
CLT="${CLT:-$HOME/qnxinstall/qnxsoftwarecenter/qnxsoftwarecenter_clt}"
[ -x "$CLT" ] || { echo "qnxsoftwarecenter_clt not found at $CLT (set CLT=...)"; exit 1; }
read -rp "myQNX email: " MYQNX_USER
read -rsp "myQNX password (typed here only, not stored): " MYQNX_PASSWORD; echo
export MYQNX_USER MYQNX_PASSWORD
"$CLT" -syncLicenseKeys -myqnx.user="$MYQNX_USER" -myqnx.password="$MYQNX_PASSWORD" -listLicenseKeys
"$CLT" -mirror -myqnx.user="$MYQNX_USER" -myqnx.password="$MYQNX_PASSWORD"
"$CLT" -cleanInstall -destination "$HOME/qnx800" -installBaseline com.qnx.qnx800 \
  -myqnx.user="$MYQNX_USER" -myqnx.password="$MYQNX_PASSWORD"
unset MYQNX_PASSWORD
echo "SDP installed at ~/qnx800"
