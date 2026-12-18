![project logo](./docs/logo.png)

## Description
Xenon is a self contained chat server for small to medium sized groups of friends,
with public and hidden rooms.

Unlike Discord-style clones, this repo is not an ecosystem of deployable web services.
It is a single server application built in Rust using SQLite so that it is immediately
deployable.

### Summary of the Server
The room types are as follows:
- Public: Open to anyone on the server
- Hidden: Non-discoverable and require an invite
  - They can function as a DM (ie. 1-to-1 room between two users)

Each room sets its own permissions for members, for example:
- Post
- Attach (files)
- Create Invites
- Rename Room
- Etc.

The primary form of communication is via messages. A message can be plain text,
links, file attachments, etc. Attachments can have a size and count limit
(both of which are set in the server config).

User accounts can be one of the following global roles:
- Admin: Can kick users and delete messages from public room
- Member: Regular permissions (file upload, create rooms, etc)
- Visitor: Can join and post in rooms (cannot upload files nor create rooms)
  - New users are Visitors by default

## Documentation
- [Building](docs/BUILDING.md): building from source
- [Hosting](docs/HOSTING.md): setup and running
- [Configuration](docs/CONFIG.md): `config.toml` options
- [Commands](docs/COMMANDS.md): console commands
- [TypeScript Bindings](docs/BINDINGS.md): API types for TypeScript clients

## API
The server exposes a REST API along with a WebSocket that delivers live events.
A document will be provided when the server reaches 1.0 and versions the endpoints.

## AI Usage:
Refer to the [AI Usage](docs/AI_USAGE.md) document for more details on how AI is used in the project.

## License:
TBD / Expect completely free usage one. Cannot be decided until project is mostly complete as external
libraries are used and their licenses need to be vetted.
