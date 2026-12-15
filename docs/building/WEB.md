# Building Web Client

Requires Node.js `^20.19.0` or `>=22.12.0`, which includes npm.

Install dependencies from the lockfile, then build:
```bash
cd web
npm ci
npm run build
```

The built files are written to `web/dist`.

## Development Server

```bash
npm run dev
```

Serves the web client with live reload, reachable from other devices on the
network. The login form starts empty in development, so enter the server's
address, such as [http://localhost:3000](http://localhost:3000).

## Type Checking

```bash
npm run check
```

Runs `svelte-check` on the Svelte and TypeScript sources, and `tsc` on the Vite
configuration.

## Bindings

The TypeScript types for the server's API are generated from the Rust types. After
changing them, regenerate the bindings from the `crates/types` directory:
```bash
cargo bindings
```
