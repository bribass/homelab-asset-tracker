# Homelab Asset Tracker (HAT)

Homelab Asset Tracker is a small web-based asset tracker intended for homelab use.  It features:

* Single binary written in Rust
* Stores data in a Postgres database
* Authentication managed by LDAP, but can also reference non-LDAP external users

More details as features are implemented.

## Configuration

The application reads a TOML configuration file containing `bind_addr`:

```toml
bind_addr = "0.0.0.0:3000"
```

Specify the file as the first command-line argument. If omitted, `HAT_CONFIG`
is used; if that is unset, the application reads `/etc/hat.toml`. The
application exits with an error if the selected file cannot be read or parsed.
