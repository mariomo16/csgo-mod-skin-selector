# CS:GO Mod Skin Selector

Unofficial desktop app to browse and pick arms, sleeves and skins from the [[CS:GO Mod] For CS:S](https://gamebanana.com/mods/217513), save loadouts and export the selected files.

Built with [Tauri](https://tauri.app) (Rust) and [SvelteKit](https://svelte.dev/docs/kit) (TypeScript).

## Requirements

- Windows 10/11 (WebView2)
- [Node.js](https://nodejs.org) + [pnpm](https://pnpm.io)
- [Rust](https://rustup.rs) and the MSVC build tools

## Development

```bash
pnpm install
pnpm tauri dev      # run the app
pnpm check          # type-check
pnpm tauri build    # build the installer
```

## Project layout

- `src/` - Svelte frontend (routes, components, stores, static skin images)
- `src-tauri/` - Rust backend (mod scanning, file handling, user data)
