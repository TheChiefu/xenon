![project logo](./assets/logo.png)

## Description
This repository is a set of tools for chatting between a small to medium
sized groups of friends.

If is composed of:
- Xenon (server): Self contained instance with public/hidden rooms
- Web Client: To connect to Xenon servers (single page hosted)
- Desktop Client (In Development): To connect to Xenon servers (native OS libraries)

Unlike Discord-style clones, this repo is not an ecosystem of deployable web services.
It is a single server applications built in Rust using SQLite so that it is immediately
deployable and a simple static web client to connect to servers.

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

## Building
See the following guides for each section:
- [Server](docs/building/SERVER.md): building from source
- [Web Client](docs/building/WEB.md): building from source

## Hosting
See the following guides, relevant to each section:
- [Server](docs/hosting/SERVER.md): setup and running
  - [Configuration](docs/server/CONFIG.md): `config.toml` options
  - [Commands](docs/server/COMMANDS.md): console commands
- [Web Client](docs/hosting/WEB.md): serving the web client

## API
The server exposes a REST API along with a WebSocket that delivers live events.
A document will be provided when the server reaches 1.0 and versions the endpoints.

## AI Usage:
Refer to the [AI Usage](docs/AI_USAGE.md) document for more details on how AI is used in the project.

## License:
TBD / Expect completely free usage one. Cannot be decided until project is mostly complete as external
libraries are used and their licenses need to be vetted.
