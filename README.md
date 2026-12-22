<div align="center">

<img src="apps/desktop/src-tauri/icons/icon.svg" width="88" alt="">

# Coffret

A small, local password manager for Windows.<br>
No cloud, no accounts, no network requests.

**English** · [Español](README.es.md)

<img src="docs/images/dark.png" width="820" alt="Coffret showing a list of entries and the details of one of them">

</div>

> [!WARNING]
> This is a learning project and nobody has audited it. Try it with made-up data first, and go through
> [the checklist](#before-you-store-real-passwords) before trusting it with anything real.

## What it does

- **Keeps everything in one encrypted file** on your computer.
- **Opens with Windows Hello** (PIN, fingerprint or face). It still asks for your master password every 7, 14 or 30 days, so you don't forget it.
- **Searches from anywhere:** press a shortcut you choose, type, hit Enter and paste. Coffret can keep running next to the clock when you close it, and start with Windows.
- **Locks itself** when you lock Windows or put it to sleep, and after 1 minute to 1 hour without use (5 minutes by default), and hides everything on screen.
- **Clears the clipboard** 30 seconds after you copy a password, and keeps it out of the Windows clipboard history.
- **Makes encrypted backups** after every change, in a folder you choose. It suggests iCloud Drive or OneDrive if you use them, and keeps the last 10 plus one per day for 30 days.
- **Imports your passwords** from a CSV exported by Chrome, Edge, Firefox, Bitwarden, 1Password or Apple.
- **Points out weak and repeated passwords,** without sending them anywhere.
- **Generates passwords** of 12 to 64 characters.
- **Looks the way you want:** dark or light, any color, in English or Spanish.

<p align="center">
  <img src="docs/images/light.png" width="32%" alt="Light theme in blue">
  <img src="docs/images/green.png" width="32%" alt="Dark theme in green">
  <img src="docs/images/locked.png" width="32%" alt="Lock screen in violet">
</p>

<p align="center">
  <img src="docs/images/quick.png" width="480" alt="Quick search with three results and its keyboard shortcuts">
</p>

## Download

Get `Coffret-setup.exe` from the [latest release](https://github.com/keevsz/coffret/releases/latest) and open it. It installs Coffret for your user, without administrator rights, and adds it to the Start menu. To update, open the new installer. Uninstalling never touches your vault. You need Windows 11.

If you prefer not to install anything, `Coffret.exe` is the same app in a single file.

Windows will warn you that it comes from an unknown publisher, because it isn't signed with a paid certificate. GitHub builds it from this code, and each release includes its SHA-256 so you can check your download. You can also build it yourself.

## Security

| | |
|---|---|
| **Master password → key** | Argon2id with 256 MiB of memory, 3 passes and 4 lanes |
| **Encryption** | XChaCha20-Poly1305, with a new random nonce on every save |
| **Tampering** | Changing any byte of the file, header included, makes it fail to open |
| **Saving** | A power cut leaves the old version or the new one, never a mix |
| **Memory** | Keys and entries live in Rust and are wiped when the vault locks |

The cryptography comes from the [RustCrypto](https://github.com/RustCrypto) libraries; none of it is homemade.

**What it can't protect you from:**

- Malware running under your Windows user, which can read the keyboard, the screen or the memory.
- A weak master password.
- Forgetting your master password. There is no way to recover it.
- Someone swapping the file for an older valid copy: it opens without a warning.

The full threat model and the file format are in the [design document](docs/design.md) (in Spanish).

## Build it

You need Windows 11, [Rust](https://rustup.rs) 1.90 or later with the Visual Studio C++ build tools, and [Bun](https://bun.sh).

```powershell
cd apps/desktop
bun install
bun run tauri build --no-bundle
```

The app ends up in `target/release/Coffret.exe`. Without `--no-bundle`, it also makes the installer, in `target/release/bundle/nsis`.

## Your files

Everything is in `%USERPROFILE%\Vault`. `vault` is the project's internal name.

| File | What it is |
|---|---|
| `personal.vault` | The encrypted vault |
| `personal.vault.bak` | The previous version, also encrypted |
| `personal.hello` | Windows Hello access; only works on this PC |
| `settings.json` | Backup folder, look, language and shortcut |
| `before-restore-*.vault` | The vault you had before restoring a backup |

If `personal.vault` gets damaged, choose **Restore from a backup** and open `personal.vault.bak`.

### Before you store real passwords

- [ ] Create a vault with made-up data and use it for a few days.
- [ ] Turn on Windows Hello, close the app and get back in.
- [ ] Choose a backup folder and check that a backup shows up there.
- [ ] Actually restore that backup.
- [ ] Write your master password on paper and keep it somewhere safe.

## How it's organized

The engine knows nothing about windows, so it can be read and tested on its own.

| Folder | What's inside |
|---|---|
| `crates/core` | The engine: encryption, file format, saving and backups |
| `crates/hello-window` | Attaches the Windows Hello dialog to the app window |
| `crates/cli` | A small terminal test bench |
| `apps/desktop/src` | The interface: React and TypeScript |
| `apps/desktop/src-tauri` | Connects the interface with the engine and Windows, using Tauri |
| `docs` | [Design](docs/design.md), [how it works](docs/learned.md) and [window API](docs/desktop-api.md), in Spanish |

## Development

Run the app without touching your real vault:

```powershell
$env:VAULT_DEV_DIR = "$env:TEMP\vault-dev"
cd apps/desktop
bun run tauri dev
```

Tests and checks:

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The interface has its own tests. They open the real app with an empty, temporary vault. They take about three minutes and press real keys, so leave the computer alone while they run:

```powershell
cd apps/desktop
bun run test:build
bun run test:app
```

**Publishing a version:** write `docs/releases/v0.2.0.md`, change the version in `Cargo.toml` and `package.json`, and push a `v0.2.0` tag. GitHub builds it, tries the installer and publishes it. Push a `release/0.2.0` branch first to rehearse without publishing.

Before updating dependencies, look for known vulnerabilities with `bun audit` and [`cargo audit`](https://crates.io/crates/cargo-audit).

**Adding a language:** copy `apps/desktop/src/lib/i18n/en.ts`, translate it and register it in `languages.ts`. The project won't compile if a text is missing.

## License

[MIT](LICENSE)
