# ORE Browser — Performance Principles

ORE targets a responsive desktop experience with low idle resource use. Performance is an architectural constraint, not a late cleanup task.

## Current baseline

The repository starts with a dependency-free Rust browser-state crate and a small development binary. There is no native UI, renderer, or live Orion integration yet, so no startup, RAM, CPU, or page-load benchmark is claimed.

## Engineering rules

1. **Keep the browser core dependency-light.** Browser state must not depend on a UI toolkit, graphics API, async runtime, or Orion implementation crate.
2. **Avoid unnecessary background work.** No permanent polling loops, busy waits, or always-on worker pools without a measured need.
3. **Use bounded queues.** Events, IPC messages, downloads, and resource pipelines must have explicit limits and backpressure.
4. **Keep ownership clear.** Prefer owned data at subsystem boundaries; avoid shared mutable global state and unnecessary reference counting.
5. **Allocate deliberately.** Reuse buffers in hot paths, avoid cloning large documents or image buffers, and keep caches bounded.
6. **Make rendering demand-driven.** Schedule frames for invalidated content rather than continuously repainting an idle window.
7. **Separate browser chrome from page rendering.** The UI toolkit must never become a hidden web renderer.
8. **Profile before optimizing.** Track cold startup, idle RAM, active-page RAM, CPU while idle, navigation latency, and frame time on documented hardware.
9. **Treat release builds differently.** Use optimized release settings; do not use release-only behavior to hide correctness or test failures.
10. **Prefer simple components.** Every dependency must justify its binary size, memory overhead, maintenance cost, and security surface.

## Initial optimization settings

The workspace release profile uses size-oriented optimization, thin LTO, one codegen unit, and symbol stripping. These settings reduce release artifact overhead; they do not guarantee lower runtime memory or faster page rendering.

## Measurement gates

Before preview release, publish reproducible measurements for:

- Cold and warm startup time.
- Idle resident memory after startup settles.
- Memory per additional idle tab.
- CPU usage while idle and while scrolling.
- Navigation milestones and first rendered frame.
- Peak memory while loading representative documents and images.

Record OS, CPU, RAM, build profile, commit, and test page set with every result. Compare like-for-like builds; do not publish unsupported performance claims.
