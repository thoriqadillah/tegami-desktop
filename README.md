<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/app-icon-dark.png" />
    <img src="assets/app-icon.png" alt="Tegami" width="128" height="128" />
  </picture>

  <h1>Tegami</h1>

  <p>
    <strong>English</strong> ·
    <a href="docs/readme/README.es.md">Español</a> ·
    <a href="docs/readme/README.de.md">Deutsch</a> ·
    <a href="docs/readme/README.fr.md">Français</a> ·
    <a href="docs/readme/README.pt-BR.md">Português (Brasil)</a> ·
    <a href="docs/readme/README.ru.md">Русский</a> ·
    <a href="docs/readme/README.ja.md">日本語</a> ·
    <a href="docs/readme/README.zh-Hans.md">简体中文</a> ·
    <a href="docs/readme/README.md">More</a>
  </p>

  <p><strong>Blazing fast mail. No bloat.</strong></p>

  <p>
    A native email client for macOS, Windows and Linux, written in Rust and drawn on the GPU with <a href="https://www.gpui.rs">GPUI</a>.<br />
    Every action is one key, your mail stays on your computer, and there is nothing in it you didn’t ask for.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 or newer" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 or newer" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-8b7cff?style=flat" alt="GPUI" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=flat" alt="GPL-3.0 license" /></a>
    <a href="https://nimbra.me/discord"><img src="https://img.shields.io/badge/chat-Discord-5865F2?style=flat&logo=discord&logoColor=white" alt="Discord" /></a>
  </p>

  <p>
    <a href="https://nimbra.me"><strong>nimbra.me</strong></a> ·
    <a href="#features">Features</a> ·
    <a href="#install">Install</a> ·
    <a href="#keys">Keys</a> ·
    <a href="#privacy">Privacy</a> ·
    <a href="docs/guide.md">Guide</a> ·
    <a href="CONTRIBUTING.md">Contributing</a> ·
    <a href="https://nimbra.me/discord">Discord</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/showcase-dark.png" />
    <img src=".github/assets/showcase-light.png" alt="Nimbra's window: the sidebar with the split inbox, mailboxes and labels, the thread list, and an open email." width="100%" />
  </picture>
</p>

## Features

- **Fast by nature.** Native Rust on the GPU, no Electron.
- **One key for everything.** `E` done, `H` snooze, `R` reply, `⌘K` any action.
- **Every account, one inbox.** Gmail, Microsoft, IMAP and JMAP, one search.
- **[Spaces](https://nimbra.me/spaces).** Work, Personal and more, each with its own inbox.
- **Inbox categories.** People, Notifications and Newsletters, or Important and Other, each with a count, per account.
- **Snooze, reminders,** undo send and send later.
- **Open tracking.** See when your emails are opened, and by whom: an eye on sent rows, an Activity list, and a notification on each open. With your own pixel server ([tegami-pixel](https://github.com/thoriqadillah/tegami-pixel), a free Cloudflare Worker), off until you set it up.
- **Private.** Your mail stays on your computer, encrypted, offline too.
- **[AI writing help](https://nimbra.me/ai).** With the model you choose, off until you want it.
- **[Assistants](https://nimbra.me/assistants).** Claude, Cursor or any MCP app, in the accounts you allow.
- **Light and dark [themes](https://nimbra.me/themes),** plus [community ones](https://themes.nimbra.me/).
- **Speaks your language,** following your system's.
- **[Accessible to everyone](https://nimbra.me/accessibility).** Screen readers and the keyboard, everywhere.

[Everything it does](docs/guide.md#features)

## Themes

Ten color sets, each in light and dark, and the list laid out your way: beside the reading pane or across the window, at three densities. All in Settings › Appearance. [Try them all on nimbra.me/themes](https://nimbra.me/themes).

### Layouts

<table>
  <tr>
    <th>Right of list</th>
    <th>No split</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nimbra-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nimbra-light.webp" alt="The list beside the reading pane, at the Default density." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/layout-no-split-dark.webp" />
        <img src="https://nimbra.me/readme/themes/layout-no-split-light.webp" alt="The list across the whole window, one line a row (Comfortable)." width="100%" />
      </picture>
    </td>
  </tr>
</table>

### Colors

<table>
  <tr>
    <th>Nimbra</th>
    <th>Mono</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nimbra-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nimbra-light.webp" alt="Nimbra in the Nimbra colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/mono-dark.webp" />
        <img src="https://nimbra.me/readme/themes/mono-light.webp" alt="Nimbra in the Mono colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
  </tr>
  <tr>
    <th>One</th>
    <th>Nord</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/one-dark.webp" />
        <img src="https://nimbra.me/readme/themes/one-light.webp" alt="Nimbra in the One colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/nord-dark.webp" />
        <img src="https://nimbra.me/readme/themes/nord-light.webp" alt="Nimbra in the Nord colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
  </tr>
  <tr>
    <th>JetBrains</th>
    <th>Meridian</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/jetbrains-dark.webp" />
        <img src="https://nimbra.me/readme/themes/jetbrains-light.webp" alt="Nimbra in the JetBrains colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/meridian-dark.webp" />
        <img src="https://nimbra.me/readme/themes/meridian-light.webp" alt="Nimbra in the Meridian colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
  </tr>
  <tr>
    <th>Catppuccin</th>
    <th>Tokyo Night</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/catppuccin-dark.webp" />
        <img src="https://nimbra.me/readme/themes/catppuccin-light.webp" alt="Nimbra in the Catppuccin colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/tokyonight-dark.webp" />
        <img src="https://nimbra.me/readme/themes/tokyonight-light.webp" alt="Nimbra in the Tokyo Night colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
  </tr>
  <tr>
    <th>Gruvbox</th>
    <th>Rosé Pine</th>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/gruvbox-dark.webp" />
        <img src="https://nimbra.me/readme/themes/gruvbox-light.webp" alt="Nimbra in the Gruvbox colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="https://nimbra.me/readme/themes/rosepine-dark.webp" />
        <img src="https://nimbra.me/readme/themes/rosepine-light.webp" alt="Nimbra in the Rosé Pine colors: the sidebar, the list and an open newsletter." width="100%" />
      </picture>
    </td>
  </tr>
</table>

Looking for more? [Browse the community themes](https://themes.nimbra.me/), or share your own.

## Accounts

| Account | How Nimbra connects |
| --- | --- |
| Gmail, Google Workspace | IMAP and SMTP with an [app password](https://nimbra.me/help/app-passwords#gmail) while Google reviews Nimbra; accounts that signed in with Google before keep the Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP and SMTP, signed in with Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, any JMAP server | JMAP, with an API token or the password |
| iCloud, Yahoo, Zoho, any other | IMAP and SMTP, with the password or an app password |

New mail arrives at once where the server supports it (IMAP IDLE, JMAP push), and only what changed is fetched (CONDSTORE). Passwords and sign-ins stay in your system's keychain. Not supported yet: POP3, and Exchange servers over EWS or ActiveSync. [Connecting your mail](docs/accounts.md) has the details.

## Install

- **Mac** (macOS 12+): [`Nimbra.dmg`](https://nimbra.me/download), or `brew install --cask nimbra-mail/tap/nimbra`
- **Windows** (10 and 11): [`Nimbra-Setup.exe`](https://github.com/nimbra-mail/desktop/releases/latest). Windows may warn about an unknown publisher: choose **More info**, then **Run anyway**.
- **Linux** (Ubuntu 24.04+, Debian; x86_64 and arm64): `sudo apt install ./nimbra_<version>_<arch>.deb`
- **Fedora 40+, openSUSE Tumbleweed:** `sudo dnf install ./nimbra-<version>-1.<arch>.rpm` (`zypper install` on openSUSE)
- **Arch, Manjaro, EndeavourOS, Arch Linux ARM:** add Nimbra's repository once, as [nimbra.me/downloads](https://nimbra.me/downloads) shows, then `sudo pacman -Syu nimbra-bin`. Or download the release's `PKGBUILD`, then `makepkg -si`.
- **Any distribution, nothing to install:** the release's AppImage (`nimbra-<version>-linux-<arch>.AppImage`, WPE WebKit inside): `chmod +x` it and run it. Needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 and later).
- **Or** the release's tarball, then `./install.sh` (into `~/.local`, no root).

Nimbra updates itself on the Mac and Windows, and with the system's updates on Linux: the .deb and the .rpm add Nimbra's repository (apt, dnf, zypper), on Arch `pacman -Syu` brings new versions, and the AppImage and the tarball's Nimbra update themselves. Every Linux package and repository is signed with the key `DFD9 A1F5 CE28 3D88 4C38 6096 E9C5 9CB2 22B3 28D5`. It is in alpha: expect rough edges. [Connecting your mail](docs/accounts.md) covers Gmail, Microsoft, IMAP and JMAP, [CHANGELOG.md](CHANGELOG.md) has what's new, and [Developing Nimbra](docs/development.md) has how to build it yourself.

## Keys

| Key | Action |
| --- | --- |
| `J` / `K` | Next / previous thread |
| `E` | Mark done |
| `H` | Snooze |
| `R` / `C` | Reply / new message |
| `/` | Search |
| `⌘K` | Any action, by typing |
| `?` | Every shortcut |

Every key can be changed in **Settings › Shortcuts**. The full list is in [docs/keys.md](docs/keys.md).

## Privacy

- **No Nimbra server.** Nimbra talks straight to your mail servers.
- **Encrypted at rest,** with sign-ins and the key in the Keychain (Credential Manager on Windows, the login keyring on Linux).
- **Locked-down email:** no scripts, nothing remote but images, and in the reader, images only when you ask.
- **Assistants only when you say so.** Off by default and local only; mail an assistant reads goes to its provider.
- **Anonymous usage counts only:** how many computers open Nimbra each day, with the app and system version. Nothing about you or your mail. Turn it off in **Settings › Privacy & Security**; [`src/usage.rs`](src/usage.rs) is all of the code.

[Privacy and security](docs/privacy.md) has every detail, the telemetry event included.

## Documentation

- [Using Nimbra](docs/guide.md): reading, organising, snooze, blocking, writing
- [Keyboard shortcuts](docs/keys.md)
- [Connecting your mail](docs/accounts.md)
- [Privacy and security](docs/privacy.md)
- [Assistants (MCP)](docs/assistants.md)
- [Developing Nimbra](docs/development.md) and [testing](docs/testing.md)

## Tegami: change, update and release

Tegami is a personal fork of Nimbra with open tracking. It uses three repos, cloned side by side:

```
tegami/
  tegami-core/      the mail engine (fork of nimbra-mail/core)
  tegami-desktop/   this app (fork of nimbra-mail/desktop)
  tegami-pixel/     the open-tracking server (Cloudflare Worker), see its README
```

### Versions

Tegami counts its own releases on top of upstream's version: `0.1.85-tegami-1`,
`0.1.85-tegami-2`, … then `0.1.86-tegami-1` after merging upstream's 0.1.86. The tag is the
same with a `v` in front (`v0.1.85-tegami-2`).

- A new tag must be higher than the installed version, or nobody is offered the update.
- Use only the `-tegami-N` suffix. Any other one (`-beta`, `-p1`) never counts as an update.

### Make a change

1. If the change touches the engine, build against your local copy of core:
   ```sh
   scripts/local-core.sh on       # uses ../tegami-core; `status` tells which is in use
   ```
2. Run and test:
   ```sh
   cargo run
   cargo test -q                  # or a part: cargo test -q --bin nimbra -- opened
   ```
   For core: `cd ../tegami-core && cargo test -q -p nimbra-core --lib`.

### Release

1. **Pixel server first,** if the app needs something new from it: `bun run deploy` in
   `tegami-pixel` (see its README). The new server must work with the old app too.
2. **Core,** if it changed: commit and push.
   ```sh
   cd ../tegami-core
   git add -A && git commit -m "…" && git push origin main
   ```
3. **Switch back to the pushed core** and take its newest commit. Never commit
   `Cargo.lock` while `local-core.sh` is on (CI refuses it).
   ```sh
   cd ../tegami-desktop
   scripts/local-core.sh off
   cargo update -p nimbra-core -p imap-proto
   cargo build
   ```
4. **Bump the version** in `Cargo.toml`, e.g. `version = "0.1.85-tegami-3"`.
5. **Commit and push:**
   ```sh
   git add -A && git commit -m "0.1.85-tegami-3: …" && git push origin main
   ```
6. **Tag and push the tag.** This starts `.github/workflows/release.yml`:
   ```sh
   git tag v0.1.85-tegami-3 && git push origin v0.1.85-tegami-3
   ```
7. **Watch it** (about 45 minutes). Say which repo: plain `gh` shows upstream's runs.
   ```sh
   gh run list -R thoriqadillah/tegami-desktop --limit 3
   gh run watch -R thoriqadillah/tegami-desktop
   ```
   It creates a GitHub release with the Linux tarball, the macOS zips, the Windows setup
   and `SHA256SUMS.txt`.
8. **Updating:** Linux installs from `install.sh` offer the update in the app. macOS and
   Windows only say a new version is out and open the releases page.

If a build fails, fix it, push, delete the tag and push it again:
```sh
git tag -d v0.1.85-tegami-3 && git push origin :refs/tags/v0.1.85-tegami-3
git tag v0.1.85-tegami-3 && git push origin v0.1.85-tegami-3
```

### Update from upstream Nimbra

Each upstream desktop release pins its core release in `Cargo.toml` (`tag = "v0.1.12x"`).
Merge both together.

```sh
# once
git -C ../tegami-core remote add upstream https://github.com/nimbra-mail/core.git
git remote add upstream https://github.com/nimbra-mail/desktop.git

# each upstream release, say desktop v0.1.86
git fetch upstream --tags
git show v0.1.86:Cargo.toml | grep 'nimbra-core = '   # → its core tag, say v0.1.125
git -C ../tegami-core fetch upstream --tags
git -C ../tegami-core merge v0.1.125 && git -C ../tegami-core push origin main
git merge v0.1.86
```

When resolving conflicts, keep Tegami's side for:
- `Cargo.toml`: the fork's git URL with `branch = "main"`, and the Tegami `version`
  (now `0.1.86-tegami-1`). Then run `cargo update -p nimbra-core -p imap-proto` and
  `cargo build`.
- `.github/`: only `release.yml` stays; upstream's other workflows stay deleted.
- Icons (`assets/app-icon*`, `assets/app-icons/`, `linux/icons`, the `.ico`, tray icons).
- `src/update.rs`, `src/update_linux.rs`, `src/system_events.rs`: Tegami's update paths.

After merging:
- `python3 ../branding/rebrand-locales.py`: new upstream text says Nimbra again. It's safe to
  run more than once.
- Look for new visible "Nimbra" text: `rg '"[^"]*Nimbra' src --glob '!*tests*'`. Most
  hits are IDs or test data.
- Run `cargo test -q`, then release as above with `-tegami-1`.

## Contributing

Bug fixes are welcome; for anything bigger, start a discussion first. [CONTRIBUTING.md](CONTRIBUTING.md) has how to run it and what a good change looks like, and [Translations](CONTRIBUTING.md#translations) how to help translate. Found a security problem? Report it privately: see [SECURITY.md](SECURITY.md). Questions or ideas? Talk to us on [Discord](https://nimbra.me/discord).

## License

Nimbra is free software, licensed under the GNU General Public License v3.0 or later ([LICENSE](LICENSE)), with an additional permission for app stores ([APP_STORE_EXCEPTION.md](APP_STORE_EXCEPTION.md)): anyone may ship Nimbra or a fork through the App Store, Google Play or the Microsoft Store, as long as its source stays available under the same license. Versions released before this change were MIT ([docs/license-history/MIT-LICENSE.txt](docs/license-history/MIT-LICENSE.txt)).
