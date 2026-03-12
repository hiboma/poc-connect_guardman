<p align="center">
  <img src="logo.png" width="300" alt="connect_guardman logo">
</p>

# connect_guard

A shared library that hooks `connect(2)` via `LD_PRELOAD` and only allows TCP connections matching a CIDR + port whitelist defined in YAML.

## Supported Platforms

- Linux x86_64 (glibc)

## Build

```bash
# Cross-compile with cargo-zigbuild (e.g., from macOS)
make build

# Native build on Linux
make CARGO_CMD='cargo build'
```

This produces `./libconnect_guard.so`.

### Build Requirements

- Rust (edition 2021)
- For cross-compilation: [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) + zig

## Usage

```bash
CONNECT_GUARD_CONFIG=./config.yaml LD_PRELOAD=./libconnect_guard.so <command>
```

```bash
# Example: if 10.0.0.0/8 ports 80,443 are allowed
CONNECT_GUARD_CONFIG=./config.yaml LD_PRELOAD=./libconnect_guard.so curl http://10.0.0.1:80
# -> connect_guard: ALLOW fd=5 -> 10.0.0.1:80

CONNECT_GUARD_CONFIG=./config.yaml LD_PRELOAD=./libconnect_guard.so curl http://8.8.8.8:53
# -> connect_guard: DENY fd=5 -> 8.8.8.8:53
# -> curl: (7) Failed to connect to 8.8.8.8 port 53: Permission denied
```

## Configuration

Specify the path to a YAML configuration file via the `CONNECT_GUARD_CONFIG` environment variable.

```yaml
allowed_cidr_and_port:
  - cidr: "10.0.0.0/8"
    ports:
      - 80
      - 443
  - cidr: "192.168.1.0/24"
    ports:
      - 22
      - 3306
```

Each entry pairs a `cidr` with a list of `ports`. Only TCP connections matching both the CIDR and port are allowed.

## Filtering Behavior

| Condition | Action |
|-----------|--------|
| TCP + CIDR/port match | Allow |
| TCP + no match | Deny with `EACCES` |
| UDP (e.g., DNS) | Pass through |
| AF_UNIX, AF_NETLINK, etc. | Pass through |
| Config file load failure | Deny all TCP connections (fail-close) |
| `CONNECT_GUARD_CONFIG` not set | Deny all TCP connections (fail-close) |

- IPv4-mapped IPv6 addresses (`::ffff:10.0.0.1`) are normalized to IPv4 before matching.
- Logs are written to stderr.

## Testing

```bash
# Unit tests
make test

# Integration tests with Docker (Ubuntu 24.04 amd64)
make docker-test

# Manual testing inside a Docker container
docker compose run --rm --entrypoint /bin/bash test
```

## File Structure

```
├── Cargo.toml
├── Makefile
├── Dockerfile
├── docker-compose.yml
├── config.yaml            # Sample configuration
├── test.sh                # Integration test script
├── docs/discussions/      # Design decisions and security analysis
└── src/
    ├── lib.rs             # connect hook function
    ├── config.rs          # YAML loading + CIDR matching
    ├── log.rs             # Signal-safe logging via write(2)
    ├── sockaddr.rs        # sockaddr parsing
    └── original.rs        # Retrieve original connect via dlsym(RTLD_NEXT)
```
