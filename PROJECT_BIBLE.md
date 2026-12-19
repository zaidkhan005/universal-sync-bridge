# Project Bible — Universal Sync Bridge

Source of truth: `Universal Sync Bridge Final Plan.md` (December 19, 2026). This document reflects that plan. Where the plan leaves a decision open, it is marked **OPEN**.

## 1. Project Identity

- **Working title:** Universal Sync Bridge (name still **OPEN** — must be settled before Google OAuth verification, because the name appears on the consent screen).
- **Repository:** `zaidkhan005/universal-sync-bridge`
- **License (code):** Mozilla Public License 2.0 (MPL-2.0)
- **License (profile registry data):** CC0 (public-domain style)
- **Status:** Foundation phase. No sync functionality implemented yet.

## 2. Vision

A free, open-source bridge app that syncs any app's data between a user's own devices through storage the user chooses (Google Drive, OneDrive, Dropbox, S3-compatible storage, a NAS, their own server, or a local drive), encrypted end to end.

"Universal" means that every app a user adds gets some path to sync, and the bridge tells the user honestly which path it is. It does not mean identical sync quality for every app. The project starts universal from day one, not narrow.

## 3. Principles (non-negotiable)

1. **Your data, your storage.** No server of ours ever holds readable user data.
2. **End-to-end encryption.** Data is encrypted on the device before upload, and keys`stay on user devices.
3. **Never lose data.** Every change is versioned and reversible.
4. **Never cheat other apps.** No emulating a vendor's cloud, no spoofing its API, no bypassing paywalls, licence checks or DRM. Only an app's own features and the user's own data on the user's own devices are used.
5. **Be honest.** Each app shows exactly how well it syncs.
6. **Free forever.** No feature is ever placed behind a paywall. No ads. No selling data.

## 4. Architecture (layers)

| Layer | Role |
| --- | --- |
| Core engine (Rust) | App-agnostic. Change detection, encryption, change log and snapshots, conflict handling, version history. |
| Storage adapters | Pluggable. Any provider that can upload, download, list, delete and rename. Optional mirroring to a second location. |
| Connectors | Folder watcher, WebDAV server, S3 endpoint, standard protocols (CalDAV, CardDAV, KOSync), official API/OAuth, export/import automation. |
| Profiles | Declarative per-app files: data paths, ignore rules, connector, schema hints, recipes, support level. |
| Translators (optional) | Canonical formats per data type so different apps with the same kind of data can share it. Originals are always kept alongside. |
| Experience layer | One setup flow, one status model, one restore screen and one conflict screen for every app. |

Rules:

- The core engine is the single source of truth for sync state.
- The UI never performs file or crypto operations directly.
- All cross-layer calls go through the defined binding layer.
- The binding layer is versioned and tested.
- Profiles may use official or documented methods only.

## 5. The fallback ladder

Every app a user adds is matched to the best available rung, and the user is told which one applies.

1. **Live connector.** The app supports WebDAV, S3, a sync folder or a standard protocol.
2. **Local data sync.** The bridge syncs the app's own data files on the device (folder watcher), with record-level SQLite merge where the schema is known.
3. **Official API or OAuth integration.** A user-authorized connector.
4. **Automated export/import.** Recorded recipes run the app's own export and import features.
5. **Guided manual mode.** The bridge stores and versions the files and tells the user exactly what to do.

Apps that only sync through their vendor's cloud use rungs 2 to 5. They never get emulation of the vendor's service.

## 6. The sync contract (identical for every app)

- Nothing is deleted without a recoverable copy.
- Every change is versioned and encrypted.
- Every sync can be previewed (dry-run) and rolled back.
- An automatic backup is taken before the first write and before any merge.
- The user is always told when something could not sync, and why.

**Handoff sync** makes snapshot-level apps feel live: pull the latest state before an app opens, push after it closes or the device sleeps.

**Sync levels** shown per app: Live, On open/close, Snapshot.

**Support levels** per profile: Verified, Community, Experimental. Experimental profiles run in dry-run mode only.

## 7. Storage and sync design

- Each device writes its own append-only log file, so two devices never write the same file.
- Periodic snapshots plus a small index file mean a new device does not have to scan everything.
- Content-hash chunking gives de-duplication and cheap delta uploads, with resumable uploads for large files.
- Where a provider supports change notifications (such as the Drive Changes API), use them. Otherwise use adaptive polling with exponential backoff and batched writes.
- A LAN peer-to-peer fast path when devices are on the same network, with cloud storage as the backup and fallback.
- Optional mirroring to a second storage location for safety.

**Conflict handling** is set per profile: last-write-wins for simple settings, three-way merge for text, per-field or CRDT merge for structured data, and visible conflict copies whenever unsure. Nothing is silently discarded.

### Supported storage

| Type | Examples |
| --- | --- |
| Consumer clouds | Google Drive, OneDrive, Dropbox, Box, pCloud, iCloud Drive (on Apple devices) |
| Object storage | Backblaze B2, Cloudflare R2, Wasabi, MinIO and other S3-compatible services |
| Self-hosted and NAS | Nextcloud, ownCloud, Synology, QNAP, TrueNAS, any WebDAV, SFTP, SMB or FTP server |
| No cloud | A local or external drive, or direct device-to-device sync on the same network |

Rclone is used for transport in the prototype because it already supports a very large number of providers. It can be replaced piece by piece later if needed.

**Google Drive specifics:** use the narrow `drive.appdata` scope (non-sensitive), allow users to supply their own API credentials, and complete OAuth verification before public release. Check Google's current rules and per-project quotas at that time.

## 8. Security and keys

- Encrypt before upload. Keys and tokens are held in the operating system's secure keystore.
- New devices are enrolled by scanning a QR code from an already enrolled device.
- A printable recovery key is offered at setup.
- No identifying telemetry.

### Security design prerequisite (must be completed before T1.4 encryption implementation)

A written security design document is required before any encryption code is written. It must cover:

- A documented threat model (assets, actors, trust boundaries, attack scenarios).
- Key generation (random vs derived) and key derivation (algorithm and parameters).
- Device enrollment, device revocation, and lost-device handling.
- Recovery key format and storage.
- Key rotation policy.
- Metadata protection (what is visible to the storage provider).
- Use of established cryptographic libraries only. No custom cryptographic protocol may be invented.
- Independent security review sign-off before merge.

## 9. Platforms and technology

| Platform | Approach |
| --- | --- |
| Desktop (Windows, macOS, Linux) | Full agent: folder watching, launch wrappers, filesystem snapshots for locked files. |
| Android | Storage Access Framework for granted folders, foreground service or WorkManager, optional Shizuku or wireless ADB for advanced users, Accessibility-based recipes. |
| iOS | File Provider extension, Files app locations, share sheet, Shortcuts automations on app open and close. Lowest ceiling: many opaque apps will stay at snapshot level, and a desktop or Android device can act as a hub for them. |

**Stack**

- Core engine: Rust, shared by every platform.
- UI: Flutter (Dart), one codebase for desktop, Android and iOS.
- Native modules: thin Kotlin (Android) and Swift (iOS and macOS) layers for background work and system integration.
- Transport: rclone to start.

Platform order: Desktop, then Android, then iOS.

## 10. User interface (for non-technical users)

The same app, layout and wording on every device.

- **Plain language.** No terms like WebDAV, SQLite or log on screen unless the user opens Advanced.
- **Three main screens:** My Apps, Where Your Data Lives, and History (restore and undo).
- **Setup in about two minutes.** Pick an app, tap Connect, and the bridge chooses the best method itself. Common storage providers are a sign-in button. NAS and servers are discovered on the network where possible.
- **Add a device by QR code.** No keys or codes to type.
- **Visible safety.** A large Undo last sync button, and the same Synced, Syncing and Needs attention icons for every app.
- **Errors come with a fix button**, not an error code.
- **Guided permission steps** with screenshots for awkward parts (Android battery settings, folder access, iOS Shortcuts), shown only when needed.
- **Accessibility and languages** from the start: screen reader support, large text, and community translations.
- **Real-user testing** with non-technical people before every major release.

## 11. Licence, funding and legal

**Licences**

- Code: MPL 2.0. It works with the App Store, keeps changes to core files open, welcomes contributors and includes a patent grant.
- Profile registry data: CC0 (public-domain style), so profiles can be freely reused and shared.
- Consider a simple contributor agreement. Have a lawyer check the final licence choice.

**Funding**

- Everything is free. A written project charter in the repository states that no feature will ever be paywalled, there will be no ads, and no data will be sold.
- Running costs are minimal because there are no servers holding user data. The registry can live in a public Git repository with static hosting.
- Real costs: an Apple Developer account (about $99 per year), a one-time Google Play fee (about $25), a code-signing certificate for Windows if wanted, and a domain.
- Donations come later, and quietly: GitHub Sponsors, Open Collective or Liberapay, shown as a small link in settings and never as a popup. Publish what the money pays for. Open-source grants are another route.

**Legal and policy rules**

- Profiles may use official or documented methods only.
- App names are used only to state compatibility. No logos, no implied endorsement, and a clear statement of non-affiliation.
- With end-to-end encryption and no user data on project servers, privacy-law obligations (for example India's DPDP Act and the EU's GDPR) are reduced but not eliminated. A privacy policy is still required before launch. Have a lawyer review the policy and any plan before adding a hosted service.
- Get a lawyer's review before public launch.

**Distribution:** GitHub releases, F-Droid, Google Play, App Store, winget, Homebrew and Flatpak.

## 12. Known limits and legitimate workarounds

| Limit | Workaround (no cheating other apps) |
| --- | --- |
| Simultaneous edits in snapshot-level apps | Soft turn system ("being edited on your phone"), pull-before-open, record-level merge where exports can be parsed, and a side-by-side choice (keep mine, keep theirs, keep both) when a conflict happens. |
| iOS restrictions | Use everything Apple officially allows (File Provider, Files, share sheet, Shortcuts). Use a desktop or Android device as a hub for apps that stay at snapshot level. |
| Ongoing profile and recipe maintenance | Community registry, recipes versioned by app version, step-by-step self-checks, a health dashboard, safe mode (backup only) when a profile breaks, automated test harness, AI-assisted profile generator. |
| Apps locked to the vendor's cloud | Their local data copy, official API, data export, and built-in backup-to-folder features. A migration helper to open alternatives. A public compatibility directory that rates how sync-friendly apps are. |
| Quality differs between apps | A uniform experience layer, one sync contract, honest sync levels shown on every app, and handoff sync. |

**Still true afterwards:** two devices editing the same snapshot-level app at once will need a version choice, opaque iOS apps will stay at snapshot level, and there is no live sync with vendor-cloud-only apps.

## 13. Build order

1. Core engine: change log, snapshots, encryption, storage adapters.
2. Connector framework: folder watcher and WebDAV first.
3. Profile and recipe format, validator, support levels.
4. Safety layer: version history, dry-run, backups.
5. Experience layer and desktop app.
6. More connectors, SQLite record-level merge, then Android, then iOS.
7. Profile registry, record-a-recipe mode, AI-assisted profile wizard, compatibility directory.
8. Prototype first: use rclone plus simple scripts with three very different real apps for a month to learn what actually hurts, before committing to the full build.

## 14. Final decisions

| Decision | Choice |
| --- | --- |
| Scope | Universal from the start |
| Storage | Any: major clouds, S3-compatible, NAS or server, local, device-to-device |
| Business model | Free, no paywalls, donations later |
| Hosted service | None |
| Code licence | MPL 2.0 |
| Registry licence | CC0 |
| Core | Rust |
| UI | Flutter, same design on all platforms |
| Native modules | Kotlin and Swift, kept thin |
| Transport | rclone to start |
| Platform order | Desktop, then Android, then iOS |

## 15. Still open

- Project name (decide before applying for Google OAuth verification, since the name appears on the consent screen).
- Which three apps to use for the prototype.
- Who the first users are (suggested: technically comfortable users, then broaden).
- Whether to adopt a contributor agreement.
- Lawyer review of licence, privacy policy and launch plan.

## 16. Non-goals

- No cloud-hosted sync service operated by us.
- No account system or user login.
- No telemetry without explicit opt-in (no identifying telemetry at all).
- No automatic conflict resolution without user consent.
- No emulation of a vendor's cloud, no spoofing its API, no bypassing paywalls, licence checks or DRM.
- No feature behind a paywall, no ads, no selling data.
