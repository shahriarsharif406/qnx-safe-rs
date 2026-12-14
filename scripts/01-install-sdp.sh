#!/usr/bin/env bash
# Installs QNX SDP 8.0 headless (Linux / GitHub Codespace).
# Prereq: QNX Software Center installed (default ~/qnx/qnxsoftwarecenter),
#         free myQNX license accepted + deployed to your own account.
#
# Lessons from a real run:
#  * myQNX passwords must be alphanumeric only.
#  * After -syncLicenseKeys the key is "Disabled" until -addLicenseKey
#    activates it; without that, the install fails with "license key is not activated".
#  * Downloads come from support7.qnx.com; if it times out, just re-run
#    (already-downloaded packages are cached in ~/.qnx).
set -euo pipefail
CLT="${CLT:-}"
for c in "$HOME/qnx/qnxsoftwarecenter/qnxsoftwarecenter_clt" "$HOME/qnxinstall/qnxsoftwarecenter/qnxsoftwarecenter_clt"; do [ -z "$CLT" ] && [ -x "$c" ] && CLT="$c"; done
[ -x "$CLT" ] || { echo "qnxsoftwarecenter_clt not found at $CLT (set CLT=...)"; exit 1; }
read -rp "myQNX email: " MYQNX_USER
read -rsp "myQNX password (typed here only, not stored): " MYQNX_PASSWORD; echo
export MYQNX_USER MYQNX_PASSWORD
"$CLT" -syncLicenseKeys -myqnx.user="$MYQNX_USER" -myqnx.password="$MYQNX_PASSWORD" -listLicenseKeys
# The synced key is printed above, e.g. [XXXX-XXXX-XXXX-XXXX-XXXX]. Pass it in
# QNX_LICENSE_KEY, or paste it when asked (keys are personal; never commit them).
if [ -z "${QNX_LICENSE_KEY:-}" ]; then read -rp "License key from the list above: " QNX_LICENSE_KEY; fi
"$CLT" -addLicenseKey "$QNX_LICENSE_KEY" -myqnx.user="$MYQNX_USER" -myqnx.password="$MYQNX_PASSWORD"
"$CLT" -mirror -myqnx.user="$MYQNX_USER" -myqnx.password="$MYQNX_PASSWORD"
"$CLT" -cleanInstall -destination "$HOME/qnx800" -installBaseline com.qnx.qnx800 \
  -myqnx.user="$MYQNX_USER" -myqnx.password="$MYQNX_PASSWORD"
unset MYQNX_PASSWORD
echo "SDP installed at ~/qnx800"
