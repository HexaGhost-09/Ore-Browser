# ORE Browser

[![CI](https://github.com/HexaGhost-09/Ore-Browser/actions/workflows/ci.yml/badge.svg)](https://github.com/HexaGhost-09/Ore-Browser/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/language-Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/first%20target-Windows%2011%20x64-blue)](https://www.microsoft.com/windows)
[![Status](https://img.shields.io/badge/status-early%20development-yellow)](docs/BROWSER_PLAN.md)

**ORE is an independent desktop web browser written in Rust, designed to be powered by the Orion browser engine.**

ORE and Orion are developed as separate projects:

- **ORE Browser** is responsible for the desktop application, browser UI, tabs, navigation, profiles, bookmarks, history, downloads, permissions, and settings.
- **[Orion](https://github.com/HexaGhost-09/Orion)** is the independent web engine responsible for web content: HTML, DOM, CSS, JavaScript integration, layout, painting, compositing, and networking.

ORE does not use Chromium, Blink, WebKit, Gecko, or an operating-system WebView as its rendering engine.

> **Project status:** Early development. The repository currently contains the Rust workspace foundation and browser-state model. Orion is attached as a Git submodule, but its embedding API is not yet wired into the browser application. ORE does not yet provide a native browser window or render websites.

## Project goals

- Build a lightweight, responsive desktop browser.
- Keep browser application code and engine code independently maintained.
- Use Rust and Cargo with clear subsystem boundaries.
- Make Windows 11 x64 the first desktop target, while keeping the architecture portable.
- Treat startup time, memory use, idle CPU use, and rendering responsiveness as design constraints.
- Build security, privacy, accessibility, and process isolation into the architecture.
- Use GitHub Actions for automated formatting, tests, linting, and release builds.

## Architecture

```text
ORE Browser
├── apps/
│   └── browser/          Browser application entry point
├── crates/
│   └── browser-core/     Tabs, navigation, and browser state
├── engine/
│   └── Orion/            Orion engine (Git submodule)
├── docs/                 Plans and engineering decisions
└── .github/workflows/    CI
```

The browser and engine remain separate repositories. ORE pins an exact Orion commit through the submodule, so browser revisions are reproducible and engine updates are intentional.

### Repository links

- [ORE Browser](https://github.com/HexaGhost-09/Ore-Browser)
- [Orion Engine](https://github.com/HexaGhost-09/Orion)
- [Browser development plan](docs/BROWSER_PLAN.md)
- [Performance principles](docs/PERFORMANCE.md)
- [Orion submodule setup and updates](docs/ENGINE_SETUP.md)

## Clone the project

Clone ORE together with its Orion engine source:

```sh
git clone --recurse-submodules https://github.com/HexaGhost-09/Ore-Browser.git
cd Ore-Browser
```

If you already cloned ORE without submodules:

```sh
git submodule update --init --recursive
```

## Development

Requirements:

- A recent stable Rust toolchain
- Cargo
- Git

The repository is configured as a Cargo workspace. GitHub Actions currently runs formatting, tests, Clippy, and a release build on Windows.

To update the pinned Orion revision intentionally:

```sh
git submodule update --remote --merge engine/Orion
git add .gitmodules engine/Orion
git commit -m "chore: update Orion engine"
git push origin main
```

See [docs/ENGINE_SETUP.md](docs/ENGINE_SETUP.md) for details.

## Roadmap

| Milestone | Scope | Status |
|---|---|---|
| 0.1 | Rust foundation, browser state, repository setup | In progress |
| 0.2 | Native window, browser chrome, tabs, navigation | Planned |
| 0.3 | Orion embedding and page rendering | Planned |
| 0.4 | Bookmarks, history, downloads, profiles | Planned |
| 0.5 | Privacy, permissions, accessibility, settings | Planned |
| 0.6 | Performance, stability, packaging, preview release | Planned |

Milestones describe planned work, not completed features. Follow [docs/BROWSER_PLAN.md](docs/BROWSER_PLAN.md) for scope and exit criteria.

## Development progress

The charts below summarize the browser application's current implementation state. Progress values are qualitative roadmap estimates, not test coverage or compatibility scores.

![ORE Browser milestone progress](https://raw.githubusercontent.com/HexaGhost-09/Ore-Browser/main/docs/assets/milestone-progress.svg)

![ORE Browser subsystem map](https://raw.githubusercontent.com/HexaGhost-09/Ore-Browser/main/docs/assets/subsystem-treemap.svg)

![ORE Browser architecture flow](https://raw.githubusercontent.com/HexaGhost-09/Ore-Browser/main/docs/assets/browser-architecture.svg)

## Performance principles

ORE aims to minimize unnecessary background work, allocations, dependencies, and idle repainting. Performance claims will be based on reproducible measurements, including startup time, resident memory, idle CPU usage, navigation latency, and frame time.

See [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

## License

ORE Browser is currently marked as MPL-2.0 in its Cargo workspace metadata. See the repository license file for the applicable terms.
