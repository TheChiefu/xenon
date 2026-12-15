# Hosting Server

## Environment Variables

| Variable | Meaning | Unset Default |
|-|-|-|
| `XENON_CONFIG` | Path of the configuration file | `config.toml` in the working directory |
| `RUST_LOG` | Log filter | `log_level` from the configuration |

## First Run

Start the server binary from the directory it will run in:

```bash
./xenon
```

On first run the log will look something like this:

```
INFO xenon: loaded configuration file: config.toml
INFO xenon: starting server
INFO xenon::storage: file storage ready at: files
INFO xenon: connected to database: chat.db
WARN xenon: no accounts exist, please create one [> help]
WARN xenon::serve: 0.0.0.0 is not a loopback address and no certificate is configured, traffic is unencrypted.
INFO xenon::serve: listening on 0.0.0.0:3000
```

Both warnings are expected:

- `no accounts exist`: since no accounts are created automatically
- `traffic is unencrypted`: since no certificate is set

The server creates these files in the working directory:

| Path | Contents |
|-|-|
| `config.toml` | Configuration |
| `chat.db` | SQLite database |
| `chat.db-wal`, `chat.db-shm` | SQLite write-ahead log |
| `files/` | Uploaded files location |
| `xenon.log` | Log file |

Type `stop` to shut the server down.

## Configuration

Settings are read from `config.toml` at startup, so stop the server, edit the file,
then start it again.

### Network

By default the server listens on TCP `0.0.0.0:3000` over plain HTTP. Change this with
`ip` and `port` under `[network]`. For HTTPS, either give the server a certificate or
put a reverse proxy in front of it.

#### HTTPS

HTTPS is optional, to serve it directly from the server set both:

```toml
[network]
certificate = "/path/to/fullchain.pem"
key = "/path/to/privkey.pem"
```

Setting only one of them stops the server from starting. If either file cannot be
read, the server exits.

#### Reverse Proxy

When a proxy such as Caddy or nginx sits in front of the server:

- Set `ip = "127.0.0.1"` so only the proxy can reach the server
- Leave `certificate` and `key` unset when the proxy handles TLS
- Add the proxy's address to `trusted_proxies`. The server then reads the client IP from `X-Forwarded-For`

```toml
[network]
ip = "127.0.0.1"
trusted_proxies = ["127.0.0.1"]
```

### Web Clients

For web clients hosted on other origins to connect, list each origin:

```toml
[network]
allowed_origins = ["https://chat.example.org", "http://123.123.123.123:8080"]
```

To accept any web client, use `["*"]`.

### Calls

Only for a server built with the `rtc` feature:
- Open the UDP range in `sockets.udp_ports` (default `50000-50099`). It must be
  reachable directly, even behind a reverse proxy.
- Set `public_url` when the server is behind NAT. Calls advertise the addresses it
  resolves to; without it, only the machine's own addresses are advertised.
- `stun_url` sets the STUN server clients use to find their own public address.

### Account Linking

Only for a server built with the `links` feature:
- Set `public_url` to the address users reach the server at. Xbox and Steam sign-in
  redirect a client's browser back to it.

## Running in the Background

Commands are typed into the terminal the server runs in. In order to run it in the
background outside the main terminal, use a multiplexer such as `screen` or `tmux`.

Here is an example `start.sh` script to launch it in the background:
```bash
#!/bin/sh
cd /path/to/xenon || exit 1
exec screen -dmS xenon ./xenon
```

Reattach with `screen -r xenon` to type commands, and detach with `Ctrl+A` then `D`.

The server also runs without a terminal, for example as a systemd service. Commands
there are then unavailable, however the server shuts down cleanly on `SIGTERM`.

## Backups

Stop the server and copy `chat.db` and `files/`. To copy the database while the
server is running, first write the write-ahead log into `chat.db`:

```bash
sqlite3 chat.db "PRAGMA wal_checkpoint(TRUNCATE);"
```
