# ⚡ Blitz — AI-Native API Client with Built-in MCP Server

<p align="center">
  <img src="assets/logo.png" alt="Blitz Logo" width="120" />
</p>

<p align="center">
  <strong>Let Cursor, Claude, and other agents call your APIs from a local Rust workbench.</strong><br/>
  53-tool MCP server, macOS Keychain secrets, Git-native sync, zero cloud accounts — native Rust speed (~10MB CLI/MCP, ~200MB GUI + OS WebView).
</p>

<p align="center">
  <a href="https://github.com/h3ma209/Blitz/releases"><img src="https://img.shields.io/github/v/release/h3ma209/Blitz?include_prereleases&label=release&color=22c55e" alt="Release"></a>
  <a href="https://github.com/h3ma209/Blitz/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/h3ma209/Blitz/build.yml?branch=master&label=build" alt="CI Build"></a>
  <img src="https://img.shields.io/badge/rust-1.83%2B-orange.svg?logo=rust" alt="Rust 1.83+">
  <img src="https://img.shields.io/badge/CLI%2FMCP-~10MB%20RAM-blueviolet" alt="~10MB CLI/MCP RAM">
  <img src="https://img.shields.io/badge/MCP-53%20AI%20Tools-brightgreen" alt="Model Context Protocol">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License: MIT"></a>
  <a href="https://h3ma209.github.io/Blitz/#support"><img src="https://img.shields.io/badge/Sponsor-SOL%20%2F%20USDC-9945FF?logo=solana" alt="Support via Solana"></a>
</p>

---

## 🗺️ Navigation Outline

| Section / Link | Where It Leads |
| :--- | :--- |
| [⚡ What is Blitz?](#-what-is-blitz) | Core architecture, Rust speed, offline privacy, and protocol overview |
| [📸 Interface Preview](#-interface-preview) | Screenshots of Workbench, WebSocket Socket Deck, Team Git, Environments & Runner |
| [📦 Downloads & Installation](#-downloads--installation) | 1-line macOS/Linux/Windows installers, Homebrew, and direct release archives |
| [🎯 Core Features & Capabilities](#-core-features--capabilities) | Protocols, Boa JS scripting, GraphQL Explorer, Diagnose & Fix, and Vault |
| [🚀 Quick Start](#quick-start) | Launch the GUI or run collections headlessly from CLI |
| [🤖 CI/CD & AI Agent Integration (MCP)](#cicd-automation--ai-agent-integration) | `blitz run` CI runner, `blitz mcp setup`, and full 53-tool MCP reference |
| [🐙 Team Collaboration via Git](#team-collaboration-via-git) | Branch-per-environment Git sync, inline diffs, and leak protection |
| [💖 Sponsor & Support Blitz](#-sponsor--support-blitz) | Solana (`SOL` / `USDC`) QR code & wallet address |
| [📄 License](#license) | MIT open-source license details |
| [⚖️ Full Comparison: Blitz vs Alternatives](#-blitz-vs-alternatives) | Bottom section: 28-feature matrix vs Postman, Bruno, Yaak, Hoppscotch, Insomnia & Thunder Client |
| [🌐 Interactive Comparison Page](https://h3ma209.github.io/Blitz/compare.html) | External web showcase (`docs/compare.html`) with filterable comparison cards |
| [📚 Full Documentation](https://h3ma209.github.io/Blitz/docs.html) | External web docs (`docs/docs.html`) covering CLI, MCP, scripts & formats |
| [🔒 Security Policy](SECURITY.md) | Repository security & Keychain secret-handling policy |

---

## ⚡ What is Blitz?

Blitz is a **lightweight, open-source API development and testing client** written in pure Rust (Dioxus). It replaces heavy Electron-based tools with a native desktop application that respects your hardware and privacy:

- **🤖 Built-in MCP server (42 tools):** Cursor, Claude, Antigravity, and Windsurf can list collections, send requests, sync OpenAPI, run perf tests, and diff responses — locally, over stdio.
- **🔒 100% Offline & Local-First:** No accounts, no logins, no cloud tracking. Your collections, tokens, and environments stay on your machine.
- **🐙 Git-Native Collaboration:** No $19/user/month cloud workspace paywalls. Save collections right inside your Git repo and sync via `git pull` / `git push`.
- **🚀 Native speed:** Instant CLI/MCP startup (&lt;20ms, ~8–10MB RSS) and a lightweight native desktop GUI (~200MB main app / ~350MB total w/ OS WebView across 9 open tabs, ~24MB binary). No bundled Chromium or multi-process Electron overhead.
- **🌐 All Major Protocols:** REST, GraphQL, WebSocket, gRPC (Protobuf), SSE, Socket.IO, and MQTT in a unified, modern interface.

---

## 📸 Interface Preview

<p align="center">
  <img src="docs/screenshots/1.landing.png" alt="Blitz Desktop Workbench — HTTP Request & Response Viewer" width="900" style="border-radius: 8px; border: 1px solid rgba(255,255,255,0.1);" />
</p>

| WebSocket Socket Deck | Git-Native Team Collaboration |
| :---: | :---: |
| <img src="docs/screenshots/2.websocket-console.png" alt="WebSocket Socket Deck & Live Frame Timeline" width="440" /> | <img src="docs/screenshots/3.team-view.png" alt="Team Collaboration & Inline Git Diffs" width="440" /> |
| **Environments & Local-Only Secrets** | **Collection Runner & Sequence Builder** |
| <img src="docs/screenshots/4.env-inspector.png" alt="Environments, Initial vs Current Values & Drift Inspector" width="440" /> | <img src="docs/screenshots/5.collection-runner.png" alt="Collection Runner with Drag-to-Reorder & Test Presets" width="440" /> |

---

## 📦 Downloads & Installation

### ⚡ 1-Line Quick Install

#### macOS
```bash
curl -fsSL https://raw.githubusercontent.com/h3ma209/Blitz/master/install.sh | bash
```
*Downloads latest DMG, installs to `/Applications/Blitz.app`, and automatically clears Gatekeeper quarantine.*

#### Linux
```bash
curl -fsSL https://raw.githubusercontent.com/h3ma209/Blitz/master/install.sh | bash
```
*Downloads latest binary and installs executable to `~/.local/bin/blitz`.*

#### Windows
**PowerShell:**
```powershell
irm https://raw.githubusercontent.com/h3ma209/Blitz/master/install.ps1 | iex
```
**Command Prompt (`curl`):**
```cmd
curl.exe -fsSL https://raw.githubusercontent.com/h3ma209/Blitz/master/install.ps1 -o install.ps1 && powershell -ExecutionPolicy Bypass -File install.ps1
```
**Git Bash / WSL:**
```bash
curl -fsSL https://raw.githubusercontent.com/h3ma209/Blitz/master/install.sh | bash
```
*Installs to `%LOCALAPPDATA%\Blitz\blitz.exe`, adds to User PATH, and creates Start Menu shortcut.*

### Homebrew Tap (recommended on macOS)
```bash
brew tap h3ma209/blitz https://github.com/h3ma209/homebrew-blitz
brew install --cask blitz
```

### Windows package managers
After manifests are accepted upstream (templates in `packaging/winget/` and `packaging/scoop/`):

```powershell
winget install --id h3ma209.Blitz -e
```

```powershell
scoop install blitz
```

Until then, use the [1-line PowerShell installer](#-1-line-quick-install) or [Releases](https://github.com/h3ma209/Blitz/releases).

### Direct Downloads
Pre-built binaries for macOS, Linux, and Windows are available directly from the **[Releases Page](https://github.com/h3ma209/Blitz/releases)**.

| Platform | Download | Package / Command |
|---|---|---|
| **macOS (Apple Silicon)** | [Blitz-macos-arm64.dmg](https://github.com/h3ma209/Blitz/releases/latest) | Drag to Applications |
| **macOS (Tarball)** | [blitz-macos-arm64.tar.gz](https://github.com/h3ma209/Blitz/releases/latest) | `tar -xzf blitz-macos-arm64.tar.gz` |
| **Linux (x86_64)** | [blitz-linux-x86_64.tar.gz](https://github.com/h3ma209/Blitz/releases/latest) | `tar -xzf blitz-linux-x86_64.tar.gz` |
| **Windows (x86_64)** | [blitz-windows-x86_64.zip](https://github.com/h3ma209/Blitz/releases/latest) | Unzip & run `blitz.exe` |
| **Cargo (Any OS)** | Source crate | `cargo install --git https://github.com/h3ma209/Blitz.git` |

### 🛡️ Install trust & OS prompts

Blitz is unsigned (no Apple notarization / Windows EV cert yet). **Prefer Homebrew, winget, or Scoop** when available. For how we handle secrets, MCP, and disclosures, see **[SECURITY.md](SECURITY.md)**.

<details>
<summary><strong>macOS Gatekeeper or “damaged app”</strong> — click to expand</summary>

Browser downloads get a quarantine flag. The [install script](install.sh) clears it automatically; otherwise:

```bash
xattr -cr /Applications/Blitz.app
```

Or right-click **Blitz** in Applications → **Open** once.
</details>

<details>
<summary><strong>Windows SmartScreen</strong> — click to expand</summary>

Use **More info → Run anyway**, or the [PowerShell installer](install.ps1) (unblocks automatically), or:

```powershell
Unblock-File "$env:LOCALAPPDATA\Blitz\blitz.exe"
```
</details>

<details>
<summary><strong>Linux permission denied</strong> — click to expand</summary>

```bash
chmod +x ~/.local/bin/blitz
```
</details>

---

## 🎯 Core Features & Capabilities

### 🔌 Multi-Protocol Support
Interact with any modern API standard in one place:
- **REST / HTTP:** Query parameters, headers, GraphQL, form-data, multipart uploads.
- **WebSockets:** Interactive bidirectional streaming, frame inspection, Socket Deck, and message presets.
- **gRPC:** HTTP/2 unary calls with JSON (`google.protobuf.Struct`) and Protobuf frame decoding.
- **MQTT:** Real-time publish and subscribe to IoT brokers.
- **SSE (Server-Sent Events):** Live streaming event reader.
- **Socket.IO:** Native engine handshake and event listener.
- **MCP (Model Context Protocol):** Direct connection to AI agent tooling and context servers.

<p align="center">
  <img src="docs/screenshot-websocket.png" alt="Blitz WebSocket & Streaming Protocol Workbench" width="900" style="border-radius: 8px; border: 1px solid rgba(255,255,255,0.1);" />
</p>

### 📑 Comprehensive Collection Workspace
Manage complex API suites with dedicated tabs:

<p align="center">
  <img src="docs/screenshot-cockpit.png" alt="Blitz Cockpit & Collection Workspace" width="900" style="border-radius: 8px; border: 1px solid rgba(255,255,255,0.1);" />
</p>

- **Instant Search & Type Filtering:** Real-time debounced sidebar search with zero UI lag. Type inline prefixes directly in the search bar to filter by node type:
  - `folder:<query>` or `f:<query>` (e.g. `folder:auth` or `folder:` alone to browse all folders)
  - `req:<query>` or `r:<query>` (e.g. `req:login` or `req:` alone to browse all requests)
  - `col:<query>` or `c:<query>` (e.g. `col:store`)
  - Alternative syntax: `is:folder`, `is:req`, `type:folder`, `type:req`
- **Overview:** Collection documentation, structure preview, and real-time statistics.
- **Authorization:** Inherited authentication (Bearer, Basic, API Key, OAuth2) applied across child requests.
- **Pre-request & Test Scripts:** Collection-wide scripting for setup, teardown, and validation.
- **Variables:** Environment and collection variable scope resolution.
- **Runner:** Batch test execution with iteration controls, delays, and pass/fail diagnostics.

### 🧪 Postman-Compatible JavaScript Testing
Write familiar assertions and workflows locally without remote runtime limits:
- `blitz.test()` and `blitz.expect()` assertion suites.
- `blitz.sendRequest()` for chained requests and token pre-fetching.
- Built-in `CryptoJS` library (`SHA256`, `HmacSHA256`, `MD5`, Base64, Hex).
- Dynamic variables (`{{$guid}}`, `{{$timestamp}}`, `{{var}}`).

### 🔐 Secure Credential Storage
Protect sensitive environment secrets and tokens:
- Native macOS Keychain integration (`Security.framework`), with an in-memory session fallback on Linux and Windows.
- Secrets stay encrypted locally and are automatically stripped before committing to Git remotes.

### 🔄 Seamless Migration & Local Mocks
- **Postman:** Import and export Postman v2.1 collections with full script fidelity.
- **OpenAPI:** Import and export OpenAPI 3.0 specifications.
- **cURL & HAR:** Paste raw terminal cURL commands or drop browser HAR files directly into the workbench.
- **Local Mock Server:** Instant zero-config HTTP mocks on `127.0.0.1` served from your saved examples.

---

## Quick Start

### Prerequisites
- [Rust Toolchain](https://rustup.rs/) (1.83+)
- macOS, Linux, or Windows

### Build and Run from Source
```bash
# Clone repository
git clone https://github.com/h3ma209/Blitz.git
cd Blitz

# Run debug build
cargo run

# Or run optimized release build
cargo run --release
```

### Install as Native Desktop App
```bash
make install
```

| Operating System | Default Install Destination | Uninstall |
|---|---|---|
| **macOS** | `~/Applications/Blitz.app` | `make uninstall` |
| **Linux** | `~/.local/share/blitz/` + `~/.local/bin/blitz` | `make uninstall` |
| **Windows** | `%LOCALAPPDATA%\Blitz\` | `powershell -File scripts/install.ps1 -Uninstall` |

---

## CI/CD Automation & AI Agent Integration

### Headless CLI Runner
Run test collections headless in your CI/CD pipelines without cloud subscriptions or proprietary API keys:

```bash
# Execute collection headless (returns exit code 0 on pass, 1 on failure)
blitz run collection.json --env staging.json
```

### 🤖 AI Agent Integration via MCP (Cursor, Claude, Antigravity, Windsurf, VS Code, Zed)
Blitz includes a built-in **Model Context Protocol (MCP)** server (`blitz mcp`), allowing AI coding assistants and autonomous agents to list collections, inspect request schemas, execute endpoints, and run API test suites directly through Blitz.

#### Automatic IDE & Agent Setup:
Blitz can automatically scan your machine for installed IDEs and AI coding agents, and configure the MCP server for you:

```bash
# Scan and interactively select which IDEs/agents to configure:
blitz mcp setup

# Or configure all detected IDEs automatically without prompting:
blitz mcp setup --all

# Or target a specific IDE:
blitz mcp setup --target cursor
blitz mcp setup --target claude_desktop
blitz mcp setup --target vscode
blitz mcp setup --target zed

# Scan only (preview detected tools without modifying configs):
blitz mcp setup --scan
```

Supported IDEs and coding agents detected out of the box:
- **Cursor** (`~/.cursor/mcp.json`)
- **Claude Desktop** (`claude_desktop_config.json`)
- **Antigravity / Gemini CLI** (`~/.gemini/antigravity/mcp_config.json`)
- **Windsurf** (`~/.codeium/windsurf/mcp_config.json`)
- **VS Code** (`~/Library/Application Support/Code/User/mcp.json`)
- **Cline** extension for VS Code (`cline_mcp_settings.json`)
- **Roo Code** extension for VS Code (`cline_mcp_settings.json`)
- **Zed** (`settings.json` context_servers)
- **Claude Code CLI** (`~/.claude.json`)

#### Manual Configuration:
If you prefer manual setup, add Blitz to your IDE's `mcpServers` configuration:

```json
{
  "mcpServers": {
    "blitz": {
      "command": "/Applications/Blitz.app/Contents/MacOS/Blitz",
      "args": ["mcp"]
    }
  }
}
```

#### Exposed MCP Tools:
- **`blitz_list_collections`**: Discover all collections, folders, and requests with folder breadcrumb paths (`path`, `folder`).
- **`blitz_get_request`**: Retrieve full request details (URL, headers, query params, body, auth).
- **`blitz_send_request`**: Execute a saved request through Blitz pipeline (returns parsed `json`, supports `save_to_env` auto-extraction, records history).
- **`blitz_execute_http`**: Run an ad-hoc HTTP request through Blitz engine (returns parsed `json`, supports `save_to_env` auto-extraction, records history).
- **`blitz_list_environments`**: List available environments, active state, and variable keys/values.
- **`blitz_set_env_var`**: Update or create an environment variable (e.g. auth token or baseUrl) directly from agent output.
- **`blitz_set_active_environment`**: Switch or clear the active environment.
- **`blitz_upsert_request`**: Create or edit request drafts in collections and folders.
- **`blitz_import_curl`**: Import raw cURL commands directly into collections.
- **`blitz_generate_code`**: Generate client code snippets (`cURL`, `Python`, `TypeScript`, `Rust`, `Go`, `Java`, `C#`) with variable interpolation.
- **`blitz_list_history`**: Query past request executions with status, latency, and timestamps.
- **`blitz_run_collection`**: Run a complete collection test suite (supports `folder` scoping) and return assertion results.
- **`blitz_suggest_assertions`**: Automatically generate test scripts & assertions (status, JSON path, headers, latency ceiling) from an HTTP response or request, with optional auto-attachment.
- **`blitz_perf_test`**: Run concurrent load/benchmark testing against any request or collection (concurrency VUs, duration) and get RPS throughput, error rate, and avg/min/max latencies.
- **`blitz_sync_openapi`**: Sync or import an OpenAPI 3.0 specification (JSON/YAML or file path) non-destructively, preserving custom tests, scripts, and auth.
- **`blitz_get_collection`**: Retrieve the full collection configuration tree (folders, requests, scripts, variables, auth) in a single call.
- **`blitz_create_environment`**: Create a new named environment with initial key-value variables and optional instant activation.
- **`blitz_delete_request`**: Delete an existing request from a collection by ID or name.
- **`blitz_start_mock`**: Spin up a local HTTP mock server (`127.0.0.1:<port>`) serving saved request examples or routes.
- **`blitz_stop_mock`**: Stop the active local mock HTTP server.
- **`blitz_export_collection`**: Export any collection as Postman v2.1 JSON or OpenAPI 3.0 specification.
- **`blitz_diff_responses`**: Compare two response payloads or compare live execution across two environments (`staging` vs `local`).
- **`blitz_delete_collection`**: Delete a collection by ID or name.
- **`blitz_generate_docs`**: Generate standalone HTML documentation (static single-file or Swagger UI) from collections.
- **`blitz_create_folder`**: Create nested organizational folders inside collections.
- **`blitz_delete_folder`**: Delete a folder and all contained requests recursively.
- **`blitz_delete_environment`**: Delete a named environment.
- **`blitz_clear_history`**: Clear execution history globally or filtered by request ID.
- **`blitz_import_har`**: Import HTTP Archive (`.har` file path or raw JSON) into collections.
- **`blitz_manage_cookies`**: Inspect or clear session cookies stored in Blitz's global cookie jar.
- **`blitz_websocket_send`**: Connect to a WebSocket endpoint (`ws://` or `wss://`), transmit text/JSON payload, capture streaming inbound frames, and gracefully disconnect.
- **`blitz_grpc_unary`**: Execute a gRPC unary procedure call over HTTP/2 with JSON body encoding (`google.protobuf.Struct`) returning response data and status code.
- **`blitz_sse_listen`**: Connect to Server-Sent Events (SSE) HTTP stream, capture streaming events (`event`, `data`, `id`), and return trace.
- **`blitz_mqtt_publish`**: Publish a message to an MQTT broker topic with QoS 1 confirmation and disconnect.
- **`blitz_mqtt_subscribe`**: Subscribe to an MQTT topic on a broker and wait for incoming message with timeout.
- **`blitz_graphql_ws_subscribe`**: Execute GraphQL subscription over WebSocket (`graphql-transport-ws`) and collect streaming payloads.
- **`blitz_socketio_emit`**: Connect to Socket.IO server, emit event with payload, and capture inbound events.
- **`blitz_lint_collection`**: Run collection health checks (unresolved variables, duplicate names, weak auth) on a collection or workspace.
- **`blitz_diff_environments`**: Compare variable drift/matching/missing keys between two environments with structured & markdown output.
- **`blitz_set_collection_var`**: Create, update, or delete collection-scoped variables.
- **`blitz_import_collection`**: Import Postman v2.1, OpenAPI 3.0, or Blitz collection JSON from raw payload or file path.
- **`blitz_mcp_call`**: Connect to an external STDIO MCP server to list its tools or invoke a tool with arguments.

#### Exposed MCP Resources:
- `blitz://collections`: Hierarchy of all collections, folders, and requests.
- `blitz://environments`: Configured environments and variables.
- `blitz://active-env`: Currently active environment with resolved key-value pairs.
- `blitz://history`: Recent execution history.

---

## Team Collaboration via Git

Sync team workspaces directly through Git without cloud intermediaries:

1. **Link Git Remote:** In the top toolbar, select **Cloud ▾ → Cloud Sync Settings…** (or open **Settings → Cloud Sync**).
2. **Work Locally:** Add endpoints, edit environments, and write tests.
3. **Sync:** Click **Sync** — Blitz pulls changes, handles merges, and pushes through standard Git (SSH or `gh` CLI).
4. **Leak Prevention:** Passwords, tokens, and local secret variables are kept local and excluded from commits.

<p align="center">
  <img src="docs/screenshots/3.team-view.png" alt="Blitz Team Collaboration & Git Cloud Activity" width="900" style="border-radius: 8px; border: 1px solid rgba(255,255,255,0.1);" />
</p>

---

## 💖 Sponsor & Support Blitz

Blitz is 100% open source under the **MIT License** — free, local-first, and no paywalled core features.

| Scan to Donate (SOL / USDC) | Wallet Details |
| :---: | :--- |
| <img src="docs/solana-qr.png" alt="Solana QR Code" width="140" /> | **Solana (SOL / USDC-SPL):**<br/>`8E2zXE8Azhnc3Q1vGLeJ9ZHCScjxixStz61aZkyJ6RXX`<br/><br/>**Phantom Handle:** `@h3ma209`<br/>**Donation Page:** [h3ma209.github.io/Blitz/#support](https://h3ma209.github.io/Blitz/#support) |

- Star the repo, share feedback, or open issues/PRs!

---

## License

Distributed under the [MIT License](LICENSE). Not affiliated with or endorsed by Postman Inc.

---

## ⚖️ Blitz vs Alternatives

> Interactive web version: [h3ma209.github.io/Blitz/compare.html](https://h3ma209.github.io/Blitz/compare.html)

| Feature | ⚡ Blitz | Postman | Bruno | Yaak | Hoppscotch | Insomnia | Thunder Client |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **AI Agents & MCP** | | | | | | | |
| Built-in MCP Server | ✅ 53 MCP tools | ⚠️ Cloud AI only | ❌ None | ❌ None | ⚠️ Beta AI | ❌ None | ❌ None |
| 1-Command IDE MCP Auto-Setup | ✅ Cursor, Claude, Windsurf, VS Code, Zed, Cline, Roo | ❌ None | ❌ None | ❌ None | ❌ None | ❌ None | ❌ None |
| Auto-Generate Test Assertions | ✅ `blitz_suggest_assertions` | ⚠️ Paid AI | ❌ None | ❌ None | ⚠️ Cloud AI | ❌ None | ❌ None |
| Response Diffing Across Envs | ✅ Local vs Staging diff | ❌ Manual | ❌ None | ❌ None | ❌ None | ❌ None | ❌ None |
| Env Variable Drift Diffing | ✅ Structured + Markdown | ❌ None | ❌ None | ❌ None | ❌ None | ❌ None | ❌ None |
| Offline 4xx/5xx Diagnose & Fix + NL Search | ✅ Built-in offline | ❌ Cloud AI | ❌ Basic search | ⚠️ Fuzzy search | ❌ Basic search | ❌ Basic search | ❌ Basic search |
| **Import & Migration** | | | | | | | |
| Postman v2.1 Import & Export | ✅ Full scripts, auth, vars | ✅ Native | ⚠️ Partial scripts | ⚠️ Partial | ✅ Yes | ✅ Yes | ⚠️ Partial |
| Non-Destructive OpenAPI 3.0 Sync | ✅ Live Disk Watch (keeps tests & auth) | ⚠️ Manual / Cloud | ⚠️ Import only | ⚠️ Import only | ✅ Yes | ✅ Yes | ⚠️ Import only |
| Browser HAR 1.2 + Raw cURL Import | ✅ Both built-in | ✅ Both | ⚠️ cURL only | ⚠️ cURL only | ✅ Both | ✅ Both | ⚠️ cURL only |
| Postman Environment JSON Impex | ✅ Import + Export | ✅ Native | ⚠️ Import | ⚠️ Import | ✅ Yes | ⚠️ Partial | ✅ Yes |
| **Speed & Engine** | | | | | | | |
| Zero Electron Bloat | ✅ Pure Rust + Dioxus | ❌ Electron | ❌ Electron | ✅ Tauri | ⚠️ Web / Tauri | ❌ Electron | ⚠️ VS Code ext |
| CLI / MCP Startup Time | ✅ `< 20 ms` | ❌ ~3,500 ms | ❌ ~1,200 ms | ⚠️ ~450 ms | ❌ ~800 ms | ❌ ~1,500 ms | ❌ Tied to IDE |
| Memory Footprint | ✅ ~10 MB CLI · ~200 MB GUI | ❌ 800 MB–1.5 GB | ⚠️ 150–300 MB | ✅ ~120 MB | ⚠️ 150–400 MB | ❌ 300–600 MB | ⚠️ VS Code RAM |
| **Privacy, Git & Secrets** | | | | | | | |
| Zero Account / 100% Offline | ✅ Never required | ❌ Mandatory cloud | ✅ Offline | ✅ Offline | ⚠️ Cloud-first | ❌ Cloud-pushed | ✅ Local |
| Free Git-Native Team Sync (Any Repo) | ✅ JSON · branch-per-env | ❌ $19+/user/mo | ✅ `.bru` files | ⚠️ Paid/Git | ❌ Paid/self-host | ❌ Paid tier | ❌ Paid tier |
| OS Keychain Vault + Git Leak Guard | ✅ macOS Keychain + auto-strip | ❌ Cloud/local | ❌ Plaintext `.env` | ⚠️ SQLite | ❌ Browser/cloud | ⚠️ Local/cloud | ❌ IDE settings |
| Collection Health Linter | ✅ `blitz_lint_collection` | ⚠️ Enterprise | ❌ None | ❌ None | ❌ None | ⚠️ Spec lint | ❌ None |
| **Protocols & Auth** | | | | | | | |
| 8 Protocols Free (REST, GQL, gRPC, WS, SSE, MQTT, Socket.IO, MCP) | ✅ All 8 included | ✅ Most | ⚠️ gRPC paid | ⚠️ No MQTT/SIO | ⚠️ No gRPC/SIO | ⚠️ No MQTT/SIO | ❌ REST/GQL only |
| 10+ Auth Schemes (OAuth1/2, AWS SigV4, Hawk, Digest, EdgeGrid) | ✅ All built-in | ✅ Yes | ⚠️ Subset | ⚠️ Subset | ⚠️ Subset | ✅ Yes | ⚠️ Subset |
| Interactive Socket Deck & Presets | ✅ WS / SSE / MQTT / Socket.IO | ✅ Yes | ❌ Limited | ⚠️ WS/SSE | ✅ Yes | ⚠️ WS/SSE | ❌ None |
| **Testing, Mocks & Docs** | | | | | | | |
| Localhost Mock Server (`127.0.0.1`) + Header Scenarios | ✅ Free & local | ❌ Cloud-only | ❌ None | ❌ None | ❌ None | ⚠️ Paid/cloud | ❌ None |
| Built-in Load / Perf Benchmarking (Concurrent VUs) | ✅ GUI + MCP (`blitz_perf_test`) | ⚠️ Paid/limited | ❌ None | ❌ None | ❌ None | ❌ None | ❌ None |
| Headless CI Runner + CSV/JSON Data-Driven Runs | ✅ `blitz run` (free) | ⚠️ Newman | ✅ Bruno CLI | ❌ None | ✅ Hopp CLI | ✅ Inso CLI | ❌ Paid CLI |
| Standalone HTML / Swagger UI Docs Export | ✅ 1-click static export | ❌ Cloud-only | ❌ None | ❌ None | ❌ Cloud-only | ❌ None | ❌ None |
| Code Snippets (cURL, JS, Python, Rust, Go, Java, C#) | ✅ 7 languages | ✅ Yes | ✅ Yes | ⚠️ Fewer | ✅ Yes | ✅ Yes | ✅ Yes |
| Capture Proxy + Cookie Jar + `pm.visualizer` | ✅ All 3 built-in | ✅ Yes | ❌ No proxy/vis | ❌ No proxy/vis | ⚠️ Ext proxy | ❌ No proxy/vis | ❌ No proxy/vis |
| **Pricing & License** | | | | | | | |
| 100% Open Source (MIT) | ✅ Full MIT | ❌ Proprietary | ⚠️ Paid Golden Ed. | ❌ Fair-Core | ✅ MIT | ⚠️ Apache + Paid | ❌ Closed source |
| Zero Feature Paywalls (Team, CLI, gRPC, Mocks) | ✅ Everything free | ❌ Seat pricing | ⚠️ Golden paywall | ❌ Commercial | ⚠️ Cloud tiers | ❌ Paid tiers | ❌ Paid tiers |
