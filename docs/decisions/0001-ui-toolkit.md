# ADR 0001: Native browser UI toolkit

- **Status:** Accepted for the first Windows desktop implementation
- **Date:** 2026-12-13
- **Decision:** Use egui through eframe for browser chrome

## Context

ORE needs a native desktop window and browser-owned controls. The UI must not use an operating-system WebView to render websites; website content belongs to Orion. The first supported platform is Windows 11 x64, with portability kept possible.

The browser UI also needs keyboard input, accessible controls, a GPU-backed drawing path, and a way to display an engine-provided surface later.

## Options considered

| Option | Advantages | Costs / risks |
|---|---|---|
| egui + eframe | Pure Rust UI, native window integration, MIT/Apache-2.0, AccessKit integration, straightforward custom chrome | Immediate-mode UI; redraw behavior and memory use must be profiled |
| Iced | MIT, structured message/update/view architecture, native desktop support | Accessibility integration is less mature in the current stable line |
| Slint | Declarative UI, retained properties, AccessKit support on its Winit path | Licensing needs careful review for the intended distribution model |

## Decision

Use eframe 0.38 with egui for the initial browser shell.

- Disable default features to avoid pulling in an unused renderer.
- Use the Glow renderer for the first Windows build.
- Enable AccessKit and bundled default fonts.
- Keep browser state in `ore-browser-core`; the UI only dispatches user actions and displays state.
- Keep the Orion integration behind a separate adapter. egui is not the website renderer.

## Consequences

- The first window and chrome can be implemented without waiting for Orion's renderer.
- The immediate-mode UI must avoid continuous repaint loops when idle.
- Startup time, idle CPU, resident memory, keyboard behavior, high-DPI scaling, and accessibility must be measured on Windows before the toolkit is considered final.
- The Glow choice is a starting backend, not a permanent engine-rendering decision. Re-evaluate it when Orion surface presentation is implemented.

## References

- [eframe 0.38 documentation](https://docs.rs/eframe/0.38.0/eframe/)
- [egui project](https://github.com/emilk/egui)
- [AccessKit](https://accesskit.dev/)
