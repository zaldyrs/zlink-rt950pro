# Private Z-Link experimental build

Use this only for personal noncommercial research. The repository is public;
do not upload the resulting firmware, backups, device fingerprint or recovery
files. This builds but does not install firmware. Hardware approval remains
separate.

## Linux / WSL2 setup

Use Ubuntu 24.04 in WSL2 or Linux, with Python 3, Git, Rustup, the pinned
upstream nightly, and upstream dependencies. On Ubuntu:

```sh
sudo apt-get update
sudo apt-get install -y git python3 binutils-arm-none-eabi pkg-config libx11-dev libxkbcommon-dev libwayland-dev libxcursor-dev libxrandr-dev libxi-dev
```

Install Rustup from https://rustup.rs if not installed. No serial drivers or
attached radio are needed for the build. Keep the checkout in the Linux
filesystem for performance. Clone this repo and check out the reviewed
development branch or exact reviewed commit; require clean git status.

```sh
python3 baseline/build_private.py --kind both --output "$HOME/zlink-v1-review"
```

The output directory must not exist. The script obtains the exact upstream
commit, applies the reviewed overlay, runs UI/core/radio/store tests, builds
the requested variant(s) with upstream mkbtf.sh, checks package contents
against the decoded binaries, and copies verified packages, review JSON and
licences to a private output directory only after every requested check passes.
The package remains unsigned and unofficial. The tool does not install
dependencies or run a device command.

The build identity is derived from the pinned source, exact presentation
overlay bytes and kind, so CI and local runs share a short ID; full digest
and revisions are recorded locally. Identical IDs alone do not prove
bit-reproducibility: compare package SHA256 and decoded SHA256. The new
checker requires the packed MCU bytes to equal the original BTF packer
output for the compiled binary, with exact padding and zero key block, and
rejects erase extent reaching the stock marker page.

Do not treat the build bundle as an approved flash candidate. Review package
reports, confirm recovery and hardware prerequisites separately. The current
radio remains on the official Ferrite baseline.

## Windows offline preflight (no flash)

First use the private build script to generate the RX and TX package and
review JSON. The radio can remain disconnected from USB during all build
and preflight operations. Copy the verified private output to a local
Windows folder, not a cloud/shared folder. Retain the exact pinned Ferrite
source/tools checkout and the verified local recovery materials.

From PowerShell in the pinned Ferrite source folder, set the local path to
the RX candidate and compare its SHA256 to rx-review.json. Run only the
offline dry-run, with the port placeholder '-' and the existing verified
SPI and marker backups. The upstream flasher skips port resolution for
--dry-run and returns before opening serial. Do not substitute a failed
backup or omit --dry-run. The developer unsigned flag is used here only
for offline inspection of the unofficial local package.

```powershell
$dir = "$env:USERPROFILE\\zlink-v1-review"
$report = Get-Content (Join-Path $dir "rx-review.json") -Raw | ConvertFrom-Json
$files = @(Get-ChildItem $dir -Filter "ZLink-v1.0-experimental-rx-*.ffw")
if ($files.Count -ne 1) { throw "Expected exactly one RX candidate" }
$ffw = $files[0].FullName
if ((Get-FileHash $ffw -Algorithm SHA256).Hash -ne $report.package_sha256) { throw "Package hash mismatch" }
$backup = Read-Host "Enter verified local recovery backup directory"
py -B .\\tools\\flash.py --dry-run - "$ffw" --dev-unsigned --backup (Join-Path $backup "spi_A.bin") --marker (Join-Path $backup "marker.bin")
if ($LASTEXITCODE -ne 0) { throw "Offline preflight failed" }
```

Enter the directory containing the previously verified local recovery files. No backup contents or
fingerprints belong in this public repo. Keep the official signed recovery
package and both independent SPI reads available. Check the actual RX review
report and dry-run output before deciding on a controlled installation.
A successful dry-run is not an electrical test, a guarantee of recovery, or
flash authorization. The TX variant remains a separate validation milestone.
