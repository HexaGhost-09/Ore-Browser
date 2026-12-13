# Ore Browser — Product and Development Plan

**Repository:** Ore-Browser  
**Engine:** Orion (maintained separately in `HexaGhost-09/Orion`)  
**Initial platform:** Windows 11 x64  
**Implementation language:** Rust

## 1. Product boundary

Ore Browser is the user-facing desktop browser. Orion is the independent web engine.

- Ore Browser owns windows, tabs, navigation UI, profiles, bookmarks, history, downloads, permissions UI, and browser settings.
- Orion owns web-platform behavior: HTML, DOM, CSS, JavaScript integration, layout, painting, compositing, networking, and browser-facing engine APIs.
- Ore Browser consumes Orion through a documented public embedding interface.
- The engine must never depend on the browser application.
- Do not embed Chromium, Blink, WebKit, Gecko, or an OS WebView as a substitute for Orion.

## 2. Technology and platform

- Rust and Cargo workspace.
- Windows 11 x64 is the first target; keep platform-specific code behind narrow interfaces for future Linux and macOS support.
- Choose a native desktop UI toolkit through an architecture decision record before implementing full browser chrome. Evaluate maintenance, accessibility, keyboard/input, DPI, GPU behavior, packaging, and licensing.
- The UI toolkit renders browser chrome only. Website content must be rendered by Orion.
- SQLite for persistent browser metadata when persistence is introduced.
- Use asynchronous runtimes only where needed; keep UI state independent of a specific runtime.
- Keep the browser/engine boundary transport-neutral so renderer and network processes can be separated later.

## 3. Logical architecture

```text
Ore Browser
  app             startup, lifecycle, window management
  ui              native browser chrome
  tabs            tab collection and active-tab state
  navigation      URL input, navigation commands, load state
  profiles        profile lifecycle and isolation
  bookmarks       bookmark model and persistence
  history         visit records and search
  downloads       download queue and file handoff
  permissions     permission prompts and decisions
  settings        preferences and policy
          |
          | public embedding contract only
          v
Orion Engine (separate repository)
  embed            stable host-facing API
  core             lifecycle and coordination
  html / dom / css document platform
  javascript       script runtime integration
  style / layout   style and geometry
  paint / gpu      drawing and presentation
  network          requests and resource loading
  security / ipc   isolation and process boundaries
```

This is a logical ownership map, not a requirement to create empty crates for every future feature. Add modules only when there is working behavior and a clear owner.

## 4. Browser feature scope

### Browser chrome
- Main application window and lifecycle.
- Tab strip: create, close, switch, pin, and restore.
- Address/search field and navigation controls.
- Loading, error, and security indicators.
- Context menus, keyboard shortcuts, accessibility.
- Light and dark themes.

### Navigation and tabs
- URL parsing and validation.
- Per-tab navigation history and loading state.
- Back, forward, reload, stop, and new navigation.
- Redirects, failed loads, external protocols, and download handoff.
- No accidental sharing of mutable document state between tabs.

### Browser services
- Bookmarks and folders.
- Browsing history and search.
- Download queue, progress, cancellation, and destination handling.
- Profiles and profile-scoped storage.
- Permission prompts and remembered decisions.
- Privacy controls, cookie/site-data controls, and private browsing.
- Settings, import/export, and session restore.

These are planned capabilities, not claims of current implementation.

## 5. Browser-to-engine contract

Ore Browser depends on a small public API, never private Orion implementation crates. The contract must cover:

1. Engine creation, configuration, and shutdown.
2. Browsing-context/page creation and destruction.
3. Navigation requests and cancellation.
4. Load lifecycle and navigation events.
5. Rendering surface creation, resize, and frame delivery.
6. Input forwarding: pointer, keyboard, touch, and scrolling.
7. Host callbacks for permissions, downloads, external protocols, and dialogs.
8. Console messages, diagnostics, and inspection events.
9. Profile and storage policy selection.
10. Error reporting and resource cleanup.

The first prototype may run in one process, but APIs must not assume this forever. Future IPC messages must be typed, validated, versioned, and capability-limited.

## 6. Roadmap

### 0.1 — Browser shell
- Audit this repository and establish the Rust application/workspace structure.
- Select and document the native UI toolkit.
- Create the native application window and lifecycle.
- Define window, tab, navigation, and browser event models.
- Define a mockable Orion engine adapter so UI work can proceed before real rendering exists.

**Exit criteria:** app launches, creates and switches tabs, accepts URL text, and runs against a mock adapter. This is not yet a web browser capable of modern sites.

### 0.2 — Navigation integration
- Implement URL parsing and navigation commands.
- Connect to Orion's public embedding API when available.
- Show loading, success, and failure states.
- Implement back, forward, reload, and stop.
- Add keyboard shortcuts and external-protocol handling.

**Exit criteria:** controlled local test documents navigate through the real Orion interface.

### 0.3 — Browser data
- SQLite schema and migrations.
- Bookmarks, folders, and history search.
- Download queue and safe destination handling.
- Profile data directories, pinned tabs, and session restore.

**Exit criteria:** data persists across restarts and remains correctly scoped to profiles.

### 0.4 — Privacy and usability
- Permission prompts and remembered decisions.
- Site-data controls and private browsing boundaries.
- Accessibility, keyboard navigation, and high-DPI behavior.
- Settings, error pages, and diagnostics.

**Exit criteria:** documented privacy behavior and automated tests cover permission/profile boundaries.

### 0.5 — Preview readiness
- Performance and memory profiling.
- Crash handling and recovery.
- Installer, update strategy, and release pipeline.
- Compatibility reporting against Orion's declared support matrix.

**Exit criteria:** a clearly labelled preview release with known limitations, reproducible builds, and no unsupported compatibility claims.

## 7. Immediate implementation order

1. Audit repository state and establish the app crate.
2. Write the UI toolkit decision record.
3. Define browser state types: window, tab, navigation state, browser events.
4. Define a mockable engine adapter.
5. Build the native window and browser chrome.
6. Add tab and navigation behavior with tests.
7. Integrate Orion only through its public embedding contract.
8. Add persistence and browser services after core contracts stabilize.

## 8. Non-goals for the first milestone

- Full modern-web compatibility.
- Extension ecosystem.
- Password manager or account sync.
- Built-in VPN, ad blocking, or AI assistant.
- Mobile ports.
- Another browser engine hidden underneath.
- Empty placeholder crates for every future feature.

## 9. Quality gates

Where applicable, each milestone should pass:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo build --workspace`
- Unit tests for state transitions and navigation.
- Explicit documentation of unsupported behavior.

Security-sensitive features must not ship based on UI presence alone. Origin policy, permission enforcement, safe IPC, sandboxing, and network policy must be designed and tested before exposing users to untrusted general web content.
