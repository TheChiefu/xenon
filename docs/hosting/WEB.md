# Hosting Web Client

The web client is a static site. Serve the built files with any static file server.

## Connecting to Servers

The login form defaults to the address the page was loaded from, and accepts any
server address. A web client served over HTTPS can only connect to servers that use
HTTPS.

## Same Machine as a Server

When the web client and a server are on the same machine, one domain can serve both
through a web server that serves the web client's files and forwards every other
request to the server, such as [Caddy](https://caddyserver.com):

```caddyfile
example.com {
    root * /path/to/xenon-web

    @static path / /index.html /assets/* /*.js /*.png /*.svg /manifest.webmanifest
    handle @static {
        file_server
    }
    handle {
        reverse_proxy 127.0.0.1:3000
    }
}
```

A file added to the web client with a name not matched by `@static` is passed to the
server instead, and returns 404.

Optional headers for the `@static` handler:
- `header Cache-Control "no-cache"`: browsers check for an updated web client on each load
- `header X-Robots-Tag "noindex"`: keeps the web client's files out of search results
