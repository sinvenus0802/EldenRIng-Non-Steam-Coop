/// Commands accepted over the named pipe (one UTF-8 line per command).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Health check — bridge replies `OK PONG\n`.
    Ping,
    /// Forward an achievement API name to Steam (e.g. `ACH ACH00`).
    Achievement(String),
    /// Flush pending stats/achievements to Steam.
    Store,
    /// Watch the given process ID and shut down automatically when it exits.
    WatchPid(u32),
    /// Ask the bridge to shut down cleanly.
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingAchievementId,
    InvalidAchievementId(String),
    Unknown(String),
}

impl ParseError {
    pub fn message(&self) -> String {
        match self {
            Self::Empty => "Empty command".to_string(),
            Self::MissingAchievementId => "ACH requires an achievement ID".to_string(),
            Self::InvalidAchievementId(id) => {
                format!("Invalid achievement ID '{id}' (use ASCII letters, digits, '_', '-')")
            }
            Self::Unknown(cmd) => format!("Unknown bridge command: {cmd}"),
        }
    }
}

pub fn parse_command(raw: &str) -> Result<Command, ParseError> {
    let line = raw.trim();
    if line.is_empty() {
        return Err(ParseError::Empty);
    }

    let mut parts = line.split_whitespace();
    let verb = parts.next().unwrap_or("").to_ascii_uppercase();

    match verb.as_str() {
        "PING" => Ok(Command::Ping),
        "STORE" => Ok(Command::Store),
        "QUIT" | "EXIT" | "SHUTDOWN" => Ok(Command::Quit),
        "WATCH" => {
            let Some(val) = parts.next() else {
                return Err(ParseError::Unknown("WATCH requires a PID".to_string()));
            };
            let pid = val
                .parse::<u32>()
                .map_err(|_| ParseError::Unknown(format!("Invalid WATCH PID: {val}")))?;
            Ok(Command::WatchPid(pid))
        }
        "ACH" => {
            let Some(id) = parts.next() else {
                return Err(ParseError::MissingAchievementId);
            };
            if id.len() > 128
                || !id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                return Err(ParseError::InvalidAchievementId(id.to_string()));
            }
            Ok(Command::Achievement(id.to_string()))
        }
        other => Err(ParseError::Unknown(other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_commands() {
        assert_eq!(parse_command("PING\r\n"), Ok(Command::Ping));
        assert_eq!(parse_command("ping"), Ok(Command::Ping));
        assert_eq!(
            parse_command("ACH ACH00"),
            Ok(Command::Achievement("ACH00".to_string()))
        );
        assert_eq!(
            parse_command("ach Elden_Lord-01"),
            Ok(Command::Achievement("Elden_Lord-01".to_string()))
        );
        assert_eq!(parse_command("STORE"), Ok(Command::Store));
        assert_eq!(parse_command("QUIT"), Ok(Command::Quit));
    }

    #[test]
    fn rejects_bad_commands() {
        assert!(matches!(parse_command("   "), Err(ParseError::Empty)));
        assert!(matches!(
            parse_command("ACH"),
            Err(ParseError::MissingAchievementId)
        ));
        assert!(matches!(
            parse_command("ACH bad!id"),
            Err(ParseError::InvalidAchievementId(_))
        ));
        assert!(matches!(parse_command("NOOP"), Err(ParseError::Unknown(_))));
    }
}
