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
