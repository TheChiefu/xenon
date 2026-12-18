# TypeScript Bindings

Web clients use the types in `crates/types` as TypeScript. Generate them from the server
version the client is built for, then copy them into the client.

Within `crates/types`:
```bash
chmod +x generate_bindings.sh
./generate_bindings.sh
```

```powershell
.\generate_bindings.ps1
```

The generated TypeScript files are then written to `crates/types/bindings`.
