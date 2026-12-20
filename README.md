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

The client uses the libostree inventory and BLS order. The first published deployment is the default. A staged tree has no boot entry. The next published tree in the same stateroot is the reserve. The helper reads boot configuration by stateroot, checksum and serial. For writes it locks the sysroot and uses libostree deployment and cleanup APIs. `boot-config [INDEX] --json` and `kargs --deploy-index=INDEX` take libostree indexes. Use the flags `default`, `booted`, `rollback` and `factory_recovery` for scripting. `menu_entry` remains a compatibility field.

Configure the libostree bootloader in the image. Cardputer uses U-Boot and retains the pinned FAT recovery checkout, version argument and separate firmware trial. Other stateroots use generic BLS. GRUB installation and firmware integration require platform testing.

The target descriptor at `/usr/lib/apk-ostree/target.json` selects a platform hook at `/usr/libexec/apk-ostree/platform-boot`. A false `platform_boot_required` disables the hook. True requires ABI 2. Omission enables legacy discovery. The adapter implements `applicable` (0 or 77), `abi-version`, retryable `prepare BASE DEPLOYMENT`, boot-time `finish` and read-only JSON `status`. A failed firmware trial can leave an OS deployment prepared. Retry `system-update` after resolving the adapter error.

## Registry and native channels

Managed registry channels use a public Cosign key at `/usr/lib/apk-ostree/cosign.pub`. Cosign authenticates a SHA-256 manifest digest using the distribution key without a transparency log. Required annotations are `ostree.commit`, `org.opencontainers.image.version`, `org.alcairn.target`, `org.alcairn.architecture`, `org.alcairn.branch` and `org.alcairn.history`. The last is a JSON array of older versions, commits and optional SHA-256 hex digests, newest first. An ancestor with no digest serves only as a continuity record.

```sh
apk-ostree system-update --releases
apk-ostree system-update --check
apk-ostree upgrade --download-only
apk-ostree upgrade --cache-only
apk-ostree rollback
```

Checks fetch metadata and signature artifacts only. The package diff requires `upgrade --preview`. Installation rechecks the tag, copies by digest and verifies the embedded Ed25519 signature, ref binding, target, architecture, version and parent before publication. Local requests are recomposed against the new base and may need APK repositories. `deploy VERSION` selects an explicit historical release. `system-update` also prepares the platform hook. An explicit `rebase REMOTE:BRANCH` selects native signed OSTree. Registry failures never route to that remote.

The [compose fixture](tools/fixtures/ostree-compose.sh) and [KVM guest](tools/test-apk-ostree-kvm.py) require disposable Alpine environments. Install the matching boot helper before the KVM run. Source checks alone establish neither VM nor device acceptance.
