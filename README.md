# apk-ostree

Atomic Alpine deployment management using APK, OSTree and OpenRC. The Rust workspace contains the CLI, daemon and compose implementation. Its initramfs patch and state-overlay service ship with the sources.

```sh
cargo test --locked -p apk-ostree
cargo build --locked --release -p apk-ostree
```

In the prepared Alcard Alpine aarch64 builder, set `ALCARD_APK_OSTREE_SOURCE` to the absolute path of this checkout. From the Alcard integration repository run `bash scripts/build-shell-apk.sh build apk-ostree` and `bash scripts/build-ostree-oci.sh build`. The first APK installs the CLI, D-Bus and OpenRC files, APK wrapper and daily job. The Alcard release-key package owns the Cardputer enrollment command. The second installs the optional native container helper and upstream notices. Both recipes are in [packaging/apk](packaging/apk).

The OCI recipe pins the bootc source archive by Git revision and SHA-512 and uses its Cargo.lock. It verifies the Alcard entry point and the export-options patch before building. The Alcard code uses GPL-3.0-or-later. The upstream ostree-ext code and its export-option changes retain the upstream MIT or Apache-2.0 terms. The helper package includes LICENSE-MIT and LICENSE-APACHE.

The [compose fixture](tools/fixtures/ostree-compose.sh) and [Alpine KVM guest test](tools/test-apk-ostree-kvm.py) require a disposable Alpine environment and built executables. Distribution images, board boot tests, channel publication and signing keys are managed by the integration project.

On a managed registry channel, `system-update --check` reads the manifest's `ostree.commit` annotation and verifies the signed commit, branch, target and upgrade ancestry against the history remote. The check defers image layers until installation. Local package requests can also require the release APK database, solver configuration and APK indexes. Images without the annotation retain the import-based check. Installing resolves the tag again and verifies the embedded commit. After a successful system update or channel switch, `system-update --reboot-ready` restarts into the prepared default through the same administrator authorization, without contacting the registry.

When the daemon copies a registry image, its transaction reports compressed bytes written and the total bytes missing from the local OCI cache for a sized single-image manifest. A cached blob is excluded from the download total. Image indexes without a selected size still report the operation phase. Verification and import follow the download.

## Platform boot updates

The installed target descriptor at `/usr/lib/apk-ostree/target.json` can set
`platform_boot_required` to true or false. False skips platform-specific
work. True requires a packaged executable at
`/usr/libexec/apk-ostree/platform-boot` before publishing a new default.
With the field absent, existing installations discover the adapter as before.

The adapter implements the following operations:

- `applicable` returns 0 on supported hardware or 77 to skip it (for example in a VM).
- `abi-version` prints `2`. Explicitly required adapters must support this ABI.
- `prepare BASE DEPLOYMENT` receives the verified base commit and the checksum
  of the selected deployment under the transaction lock. Preparation must be safe to retry.
- `finish` runs on boot after repository synchronization, including after fallback.
  The adapter owns its pending state and succeeds if it has nothing to finalize.
- `status` returns the adapter's read-only JSON inventory through the authorized
  `BootStatus` D-Bus method. With no applicable adapter the reply is `{"supported":false}`.

Install the matching adapter and boot service together in a deployment. The platform
hook covers additional boot components. Deployment menu and kernel-argument handling
in this version still uses U-Boot's `uEnv.txt`.
