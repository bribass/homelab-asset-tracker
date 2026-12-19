use serde::Deserialize;
use std::{env, error::Error, ffi::OsString, fs, io, path::PathBuf};

const DEFAULT_CONFIG_PATH: &str = "/etc/hat.toml";

#[derive(Deserialize)]
pub struct Config {
    pub bind_addr: String,
}

fn config_path(cli_path: Option<OsString>, env_path: Option<OsString>) -> PathBuf {
    cli_path
        .filter(|path| !path.is_empty())
        .or_else(|| env_path.filter(|path| !path.is_empty()))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_CONFIG_PATH))
}

pub fn load() -> Result<Config, Box<dyn Error>> {
    let config_path = config_path(env::args_os().nth(1), env::var_os("HAT_CONFIG"));
    let config_contents = fs::read_to_string(&config_path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "failed to read config file {}: {error}",
                config_path.display()
            ),
        )
    })?;
    let config = toml::from_str(&config_contents).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "failed to parse config file {}: {error}",
                config_path.display()
            ),
        )
    })?;

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_path_prefers_cli_then_environment_then_default() {
        assert_eq!(
            config_path(Some("cli.toml".into()), Some("env.toml".into())),
            PathBuf::from("cli.toml")
        );
        assert_eq!(
            config_path(None, Some("env.toml".into())),
            PathBuf::from("env.toml")
        );
        assert_eq!(config_path(None, None), PathBuf::from(DEFAULT_CONFIG_PATH));
    }

    #[test]
    fn config_deserializes_bind_addr() {
        let config: Config = toml::from_str("bind_addr = \"127.0.0.1:8080\"").unwrap();

        assert_eq!(config.bind_addr, "127.0.0.1:8080");
    }
}
