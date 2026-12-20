# Homelab Asset Tracker (HAT)

Homelab Asset Tracker is a small web-based asset tracker intended for homelab use.  It features:

* Single binary written in Rust
* Stores data in a Postgres database
* Authentication managed by LDAP, but can also reference non-LDAP external users

More details as features are implemented.

## Configuration

The application reads a TOML configuration file with these options:

| Option | Required | Description | Example |
| --- | --- | --- | --- |
| `bind_addr` | Yes | Address and port for the web server to listen on. | `0.0.0.0:3000` |
| `log_file` | No | Append logs to this file instead of writing them to stderr. Relative paths are resolved from the process's working directory. | `hat.log` |

Specify the file as the first command-line argument. If omitted, `HAT_CONFIG`
is used; if that is unset, the application reads `/etc/hat.toml`. The
application exits with an error if the selected file cannot be read or parsed.
