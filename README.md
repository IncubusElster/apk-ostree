# apk-ostree

[Русский](README.ru.md)

Atomic Alpine deployment management with APK, OSTree and OpenRC. Build the console client and its short-lived libostree helper in Alpine with Cargo, a C compiler, pkgconf, ostree-dev and glib-dev.

```sh
cargo test --locked -p apk-ostree
cargo build --locked --release -p apk-ostree
cc -Os rust/apps/apk-ostree/boot.c $(pkg-config --cflags --libs ostree-1) -o target/release/boot
```

Install the release executables as `/usr/bin/apk-ostree` and `/usr/libexec/apk-ostree/boot`. The [Alcairn recipes](https://github.com/IncubusElster/alcairn-aports) package both, the D-Bus service, OpenRC scripts, APK wrapper and daily job. Alcard owns the image, enrollment and release tooling. The optional apk-ostree-oci package includes the pinned bootc ostree-ext importer, skopeo and Cosign 3. The upstream code and export changes retain the MIT or Apache-2.0 terms and both license files. Original code is GPL-3.0-or-later.

## Deployments

The client uses the libostree inventory and BLS order. The first published deployment within the selected stateroot is its default. The global BLS selection is reported separately as `boot_default`. A staged tree has no boot entry. The next published tree in the same stateroot is the reserve. The helper reads boot configuration by stateroot, checksum and serial. For writes it locks the sysroot and uses libostree deployment and cleanup APIs. `boot-config [INDEX] --json` and `kargs --deploy-index=INDEX` take libostree indexes. Use the flags `default`, `booted`, `rollback` and `factory_recovery` for scripting. `menu_entry` remains a compatibility field.

Configure the libostree bootloader in the image. Cardputer uses U-Boot and retains the pinned FAT recovery checkout, version argument and separate firmware trial. The adapter requires matching target capabilities or legacy Cardputer evidence. A stateroot name alone selects no adapter. GRUB installation and firmware integration require platform testing.

The target descriptor at `/usr/lib/apk-ostree/target.json` selects a platform hook at `/usr/libexec/apk-ostree/platform-boot`. A false `platform_boot_required` disables the hook. True requires ABI 2 or 3. A signed platform_boot_abi of 3 requires verify BASE DEPLOYMENT and firmware readback. Omission enables legacy discovery. The adapter implements `applicable` (0 or 77), `abi-version`, retryable `prepare BASE DEPLOYMENT`, boot-time `finish` and read-only JSON `status`. A system transaction also requires `transaction-status` and an idempotent `abort DEPLOYMENT`. Install the matching adapter with the client. The client syncs an intent to /var, prepares the platform, then publishes the BLS entry. The next locked operation reconciles an interruption against the boot order. Reboot readiness binds the stateroot, checksum, serial and platform state.

## Registry and native channels

Managed registry channels use a public Cosign key at `/usr/lib/apk-ostree/cosign.pub`. Cosign authenticates a SHA-256 manifest digest using the distribution key without a transparency log. Required annotations are `ostree.commit`, `org.opencontainers.image.version`, `org.alcairn.target`, `org.alcairn.architecture`, `org.alcairn.branch` and `org.alcairn.history`. The last is a JSON array of older versions, commits and optional SHA-256 hex digests, newest first. An ancestor with no digest serves only as a continuity record.

```sh
apk-ostree system-update --releases
apk-ostree system-update --check
apk-ostree upgrade --download-only
apk-ostree upgrade --cache-only
apk-ostree rollback
```

Checks fetch registry metadata, signatures and any required APK indexes. For a different base, use `upgrade --preview` before `db diff available`. The client follows signed ancestors by digest when a history page reaches 64 entries. A completed download binds the offline request to the current deployment, key, package requests and plan. Keep the APK cache until activation. Installation rechecks the tag, copies by digest and verifies the embedded Ed25519 signature, ref binding, target, architecture, version and parent before publication. Local requests are recomposed against the new base and may need APK repositories. `deploy VERSION` selects an explicit historical release. `system-update` uses the same platform transaction. An explicit `rebase REMOTE:BRANCH` selects native signed OSTree. Registry failures never route to that remote.

For local OSTree media (`file://`), the client checks object digests during import and verifies commit signatures. After replacing a damaged source, retry the update. For local transfers, progress events require a helper advertising `verified-pull-progress`. With an older helper the client uses `ostree pull --untrusted` and omits object counters.

The [compose fixture](tools/fixtures/ostree-compose.sh) and [KVM guest](tools/test-apk-ostree-kvm.py) require disposable Alpine environments. Install the matching boot helper before the KVM run. Source checks alone establish neither VM nor device acceptance.

## Package and boot checks

Use `tools/prepare-recipes.sh ../alcairn-aports NEW_DIRECTORY` to stage the canonical recipes and their pinned Git archives. Check the pins before building. The compose lock records architecture, APK identity and SHA-256 for changed archives. Regenerate older locks from trusted inputs. Conflicting requests fail before resolution. Override reset clears both kinds of overrides and file replacement permission applies only to the current operation.

Live application uses a separate pinned checkout. Inspect `status --json` and run `apply-live --reset` before another overlay. Existing nested mounts such as state-overlay prevent live installation. Persistent updates remain available. At boot, `sync-boot-repos` creates missing directories and regular files from local package seeds in /var. Existing data survives removal and rollback. Unsupported search repository options and `--peer` are rejected.

Use `tools/test-apk-ostree-kvm.py CLIENT --grub WORK` on an isolated Alpine x86_64 KVM host with GRUB, xorriso, mtools, QEMU and an Alpine kernel. The guest boots through GRUB for the initial deployment, a kernel argument change and rollback. This does not qualify a physical board.

## Staging, recovery and the status API

`system-update --stage` prepares a deployment for shutdown. Use `system-update --lock-finalization` to require an explicit decision. Read `prepared.commit` in `status --json` before running `finalize-deployment CHECKSUM --allow-unlocked` or `cancel CHECKSUM`. The latter never cancels a different worker. Upgrade, deploy, rebase and automatic finalization share the platform preparation and BLS publication transaction. A matching boot bundle needs no rewrite. A native check fetches signed target, OS and architecture files. An OCI check verifies registry metadata without system layers. Installation checks the embedded signed tree and the final installed APK identities.

If `recovery_required` is true, save `recovery_diagnostics`, deployment identities, prepared refs and the files in `/var/lib/apk-ostree`. Keep every deployment until the boot order and firmware trial are reconciled. Plain `rollback` can select a reserve when recovery fails. Check the platform trial before rebooting. Automatic reboot and destructive cleanup are inappropriate during emergency recovery. Never discard a damaged journal just to clear the warning.

The original `db list` and `db diff` JSON format remains available with `--json`. Use `--json-v2` for `schema_version=2` and structured identities under `packages`. Each entry separates `version`, `architecture`, `checksum` and `repository` (null if the installed database lacks provenance). Status keeps its existing fields and adds `package_schema_version`, `available.package_details` and `available.layer_error`. A repository error leaves the signed base result visible. Refresh APK indexes before trying to compose again. Settings shows the pending version, asks for confirmation of a selected history entry and permits switching transport within a channel. A history entry still requires online signature checks before downloading.

Verified downloads bind the previous deployment, trust policy, repository configuration, resolved package identities and cached artifacts. Keep the receipt and package cache together until activation. `cleanup --base` retires obsolete receipts and disposable compressed blobs. Reusable blobs are checked by digest before hard linking. The disk preflight includes a reserve and an expansion estimate. A highly compressible image or large install script can still exhaust space. Registry helpers have timeouts. Cancellation stops the helper group before publication. A critical boot publication must finish or undergo recovery.
