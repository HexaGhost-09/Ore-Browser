# Orion engine submodule

Ore Browser keeps Orion as a separate repository and checks it out at
`engine/Orion` as a Git submodule.

- Upstream: https://github.com/HexaGhost-09/Orion
- Tracked branch for intentional updates: `main`
- The Ore Browser commit pins the exact Orion commit used by that browser revision.
- GitHub Actions checks out the pinned submodule recursively.

## Clone Ore Browser with Orion

```sh
git clone --recurse-submodules https://github.com/HexaGhost-09/Ore-Browser.git
```

If the repository is already cloned:

```sh
git submodule update --init --recursive
```

## Update Orion to its latest main commit

Run this from the Ore Browser repository:

```sh
git submodule update --remote --merge engine/Orion
git add .gitmodules engine/Orion
git commit -m "chore: update Orion engine"
git push origin main
```

This updates the pinned engine revision in Ore Browser. It does not merge
Orion's Git history into Ore Browser or make Orion a member of the Ore Browser
Cargo workspace.

## Important

The submodule is source availability and version pinning, not automatic runtime
integration. Ore Browser's Cargo crates must explicitly depend on Orion's
public embedding crate before the browser can render pages. That integration
should be added against Orion's actual embedding API in a separate change.
