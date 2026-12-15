# Deploying KOY Agents

For the person who installs KOY Agents on a team's computers. For one computer, the steps in the
[README](https://github.com/https-afliz-com/afliz-koy-agents-release#download) are enough.

KOY Agents is a desktop app. Agents run on the computer it's installed on, for the person signed in there, while the
app is open. There is no server edition.

## Before you start

| | macOS | Windows |
|---|---|---|
| System | macOS 11 or newer | 64-bit (x64), with Microsoft Edge WebView2. The installer downloads WebView2 if it's missing |
| File | `KOY-Agents-<version>-arm64.dmg` (Apple silicon) or `-x64.dmg` (Intel) | `KOY-Agents-<version>-x64-setup.exe` or `KOY-Agents-<version>-x64.msi` |

Linux packages aren't part of the current releases.

**The installers aren't signed by a verified developer yet.** macOS stops the first start, and Windows SmartScreen shows
a warning. Check the file before you pass it on (step 1), and check that your security policy allows it.

Installing the app on many computers doesn't change who may use it: each person needs a plan that covers their use. See
[LICENSE](LICENSE), or write to legal@afliz.com about a company agreement.

## 1. Download and check the file

Download from the [latest release](https://github.com/https-afliz-com/afliz-koy-agents-release/releases/latest) only.
GitHub shows a SHA-256 value next to each file. Compare it with your copy:

```bash
shasum -a 256 KOY-Agents-<version>-arm64.dmg
```

```powershell
Get-FileHash KOY-Agents-<version>-x64-setup.exe
```

If they differ, don't install the file.

## 2. Install

Try it on one computer before you send it to the rest.

### macOS

By hand: open the `.dmg` and drag KOY Agents into **Applications**. Open it once, then allow it in **System Settings ›
Privacy & Security › Open Anyway**.

From a script, as an administrator:

```bash
hdiutil attach -nobrowse -readonly -mountpoint /tmp/koy-agents KOY-Agents-<version>-arm64.dmg
ditto "/tmp/koy-agents/KOY Agents.app" "/Applications/KOY Agents.app"
hdiutil detach /tmp/koy-agents
```

### Windows

Choose one of the two installers and stay with it. Installing both leaves two copies of the app.

| | `-setup.exe` | `.msi` |
|---|---|---|
| Installs for | the person signed in | everyone on the computer (needs an administrator) |
| Without questions | `KOY-Agents-<version>-x64-setup.exe /S` | `msiexec /i KOY-Agents-<version>-x64.msi /qn /norestart` |
| Choose it when | people update the app themselves | you send out each version yourself |

## 3. Allow the network addresses

All of them use HTTPS (port 443), from the computer outwards. KOY Agents needs no open incoming port.

| Address | What for |
|---|---|
| `id.afliz.com`, `afliz.com`, `portal.afliz.com` | signing in, the account, app and template lists |
| `koy-licence.koyafliz.workers.dev` | the plan's licence, renewed daily |
| `relay.afliz.com` | Afliz AI Router, when it's on |
| `issuer.afliz.com` | People & devices, when it's used |
| `github.com`, `*.githubusercontent.com` | updates |
| `*.google-analytics.com`, `*.analytics.google.com`, `*.googletagmanager.com`, `firebase.googleapis.com`, `firebaseinstallations.googleapis.com` | usage sharing, only for people who agreed to it. Safe to block |

Also allow what your agents work with: the AI provider you chose, the web pages in their skills, and the apps people
connect. An agent that uses Ollama on the same computer needs no internet address for its model.

KOY Agents starts without a connection, and a paid plan keeps working until its licence's date.

## 4. Set it up for each person

1. Open the app and sign in, or use it without an account within the limits shown in the app.
2. Choose the AI in **Settings › AI providers**: Afliz AI Router, your own provider key, an OpenAI-compatible server, or
   Ollama on that computer.
3. In **Settings › Permissions**, keep **Require approval for destructive actions** and **Mask personal details
   before AI** on. Masking works by patterns, so it can miss something.
4. Turn on **No sensitive data** for agents that shouldn't read mail, calendars or files.
5. Make one agent, press **Test run**, and check its result.

New agents people make hold every result for a check. Let an agent work with fewer checks only after you've seen it do well.

## 5. Updates

With `-setup.exe` on Windows or the app on macOS, KOY Agents looks for a new version shortly after it starts and every 4
hours, then offers **Restart now**. It can only do that when the release includes `latest.json`. Version 2.0.0 doesn't:
install it yourself over the older version, as in step 2. Agents and settings stay.

To decide yourself when to update, start the app with the environment variable `KOY_NO_UPDATES=1`, and send out each
version as in step 2. Do this with the `.msi`.

Before a big update, close the app and copy its data folder.

## 6. Data, backup and removal

| | Where |
|---|---|
| Agents, results, chats and settings | macOS `~/Library/Application Support/app.koy.agents`, Windows `%APPDATA%\app.koy.agents` |
| AI keys, sign-ins and app passwords | the macOS Keychain or Windows Credential Manager, under **KOY Agents** |

- The data folder isn't encrypted by KOY Agents. Use FileVault or BitLocker, and treat backups of it as confidential.
- Close the app before you copy or restore the folder. Keys and sign-ins aren't in it, so people enter those again on a
  new computer.
- Removing the app leaves both places behind. Before a computer goes to someone else, sign out, remove the app, delete
  the folder, and delete the **KOY Agents** entries in the Keychain or Credential Manager.

## 7. Other tools and scripts

The [command line](CLI.md) and the [SDK](SDK.md) work through the open app. They are off until someone turns on
**Settings › Permissions › Let other tools use KOY Agents on this computer**, or the app starts with `KOY_LOCAL_API=1`.

The API listens on this computer only (`127.0.0.1`, port 4319, or `KOY_API_PORT`). Its token is in `local-api.json` in
the data folder and changes each time the app starts. Don't forward the port to other computers.

## Checklist

- [ ] The SHA-256 value matches the release page
- [ ] The app was tried on one computer
- [ ] The network addresses are allowed
- [ ] Each person has a plan that covers their use
- [ ] Disk encryption is on
- [ ] You know who installs updates, and how
- [ ] People know that results wait for their check

Help: support@afliz.com
