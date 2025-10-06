# FEVA Actix — Rust rewrite (Actix-Web + HTMX + Tailwind)

A port of FEVA 2.0 to Rust using:
- **Actix-Web** for the server and routing
- **SQLx (SQLite)** for storage
- **JWT + Argon2** for auth (roles: `viewer`, `operator`, `admin`)
- **HTMX** for incremental HTML updates
- **Tailwind** (via CDN for dev; optional local build)
- **SNMP** via the `snmp` crate + a background poller task

## Quick start

```bash
# 1) Install Rust toolchain + SQLite
# 2) Clone this folder and copy .env
cp .env.example .env

# 3) Build & run (debug)
cargo run

# Then open http://localhost:8080
```

### First user
On first run the DB is created with `admin` / `admin` (argon2 hash) and role `admin`.
**Change this immediately** in the Admin > Users panel.

### Devices
Edit `config/devices.yaml` to match your environment. Example is provided.

## Notes

- Tailwind is loaded via the official CDN for convenience. For production, build a static CSS file:
  ```bash
  npm i -D tailwindcss@latest
  npx tailwindcss -i static/input.css -o static/tailwind.css --minify
  ```
  Then update the `<link>` in `templates/base.html` to use `/static/tailwind.css`.

- SNMP operations are implemented with numeric OIDs from Q-BRIDGE-MIB (dot1q) and IF-MIB,
  mirroring the Python version. You may need vendor-specific tweaks to set PVID on some switches.

## License
MIT
