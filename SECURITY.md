# Security Policy

## Supported Versions

Only the latest release of the server and of each client receives fixes.

## Reporting a Vulnerability

Report it privately through [GitHub Security Advisories](https://github.com/shiwano/ggen/security/advisories/new). Do not open a public issue.

## Scope

In scope:

- Bypassing the server's Host or Origin check or its bearer token
- Reading or writing files outside the paths a request is allowed to use
- Running a binary or loading weights whose sha256 does not match the one compiled in or published
- Memory corruption reachable through a request or an uploaded file

Out of scope:

- A server deliberately exposed beyond localhost
- The content a model generates
- Bugs in `engines/` not reachable through ggen; report them upstream
