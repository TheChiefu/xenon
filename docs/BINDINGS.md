# TypeScript Bindings

The `types` crate contains the API definitions the server uses and can generate
those types as TypeScript bindings. This is meant for developers building a
client in TypeScript for web applications.

## Generating

Requires the Rust toolchain from [Building](BUILDING.md).

Navigate to `crates/types` and run the following depending on the OS.

MacOS / Linux:
```bash
chmod +x generate_bindings.sh
./generate_bindings.sh
```

Windows
```powershell
.\generate_bindings.ps1
```

The generated TypeScript files are then written to `crates/types/bindings`,
replacing any previous output.

## Contents

The bindings always include every type, including ones that are optional to server features.
This is done so that any client can target all types of servers. If not all features
are used by a client they can simply not be copied to the client repo.

64-bit integers are generated as `number` instead of `bigint`, since the server sends
them as plain JSON numbers.
