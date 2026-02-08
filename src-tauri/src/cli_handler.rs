/// CLI argument handling module
/// Separated for testability without triggering process::exit()

use crate::monitor_utils;

#[derive(Debug, PartialEq)]
pub enum CliAction {
    ListMonitors,
    SetPrimary(String),
    ShowHelp,
    None,
}

/// Parse command line arguments and determine action
/// Returns None if normal GUI mode should run
pub fn parse_args(args: &[String]) -> CliAction {
    if args.len() <= 1 {
        return CliAction::None;
    }

    if args.contains(&"--list-monitors".to_string()) {
        return CliAction::ListMonitors;
    }

    if args.contains(&"--help".to_string()) || args.contains(&"-h".to_string()) {
        return CliAction::ShowHelp;
    }

    if let Some(index) = args.iter().position(|r| r == "--set-primary") {
        if let Some(value) = args.get(index + 1) {
            return CliAction::SetPrimary(value.clone());
        }
    }

    CliAction::None
}

/// Execute CLI action and return output
pub fn execute_action(action: CliAction) -> Result<String, String> {
    match action {
        CliAction::ListMonitors => {
            let monitors = monitor_utils::enumerate_displays()?;
            serde_json::to_string_pretty(&monitors)
                .map_err(|e| format!("Failed to serialize monitors: {}", e))
        }
        CliAction::SetPrimary(id) => {
            monitor_utils::set_primary_native(&id)?;
            Ok(format!("Primary monitor set to {}", id))
        }
        CliAction::ShowHelp => Ok(
            "Multi-monitor Tray Manager CLI\n\nCommands:\n  --list-monitors    List all available monitors\n  --set-primary <ID> Set the primary monitor by ID\n  --help             Show this help"
                .to_string(),
        ),
        CliAction::None => Err("No CLI action to execute".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_no_args() {
        let args = vec!["program".to_string()];
        assert_eq!(parse_args(&args), CliAction::None);
    }

    #[test]
    fn test_parse_list_monitors() {
        let args = vec!["program".to_string(), "--list-monitors".to_string()];
        assert_eq!(parse_args(&args), CliAction::ListMonitors);
    }

    #[test]
    fn test_parse_set_primary_with_value() {
        let args = vec![
            "program".to_string(),
            "--set-primary".to_string(),
            "DISPLAY1".to_string(),
        ];
        assert_eq!(
            parse_args(&args),
            CliAction::SetPrimary("DISPLAY1".to_string())
        );
    }

    #[test]
    fn test_parse_set_primary_without_value() {
        let args = vec!["program".to_string(), "--set-primary".to_string()];
        assert_eq!(parse_args(&args), CliAction::None);
    }

    #[test]
    fn test_parse_help_long() {
        let args = vec!["program".to_string(), "--help".to_string()];
        assert_eq!(parse_args(&args), CliAction::ShowHelp);
    }

    #[test]
    fn test_parse_help_short() {
        let args = vec!["program".to_string(), "-h".to_string()];
        assert_eq!(parse_args(&args), CliAction::ShowHelp);
    }

    #[test]
    fn test_parse_multiple_args() {
        let args = vec![
            "program".to_string(),
            "--some-other-arg".to_string(),
            "--list-monitors".to_string(),
        ];
        assert_eq!(parse_args(&args), CliAction::ListMonitors);
    }

    #[test]
    fn test_parse_set_primary_with_special_characters() {
        let args = vec![
            "program".to_string(),
            "--set-primary".to_string(),
            "\\\\.\\DISPLAY1".to_string(),
        ];
        assert_eq!(
            parse_args(&args),
            CliAction::SetPrimary("\\\\.\\DISPLAY1".to_string())
        );
    }

    #[test]
    fn test_execute_help() {
        let result = execute_action(CliAction::ShowHelp);
        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(output.contains("Multi-monitor Tray Manager CLI"));
        assert!(output.contains("--list-monitors"));
        assert!(output.contains("--set-primary"));
    }

    #[test]
    fn test_execute_set_primary_invalid_id() {
        let result = execute_action(CliAction::SetPrimary("INVALID_ID_12345".to_string()));
        assert!(result.is_err());
        if let Err(e) = result {
            assert!(e.contains("not found") || e.contains("Failed"));
        }
    }

    #[test]
    fn test_execute_none_returns_error() {
        let result = execute_action(CliAction::None);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_empty_set_primary_value() {
        let args = vec![
            "program".to_string(),
            "--set-primary".to_string(),
            "".to_string(),
        ];
        // Should still parse (empty string is a value), but execution will fail
        assert_eq!(parse_args(&args), CliAction::SetPrimary("".to_string()));
    }

    #[test]
    fn test_execute_empty_set_primary_value() {
        let result = execute_action(CliAction::SetPrimary("".to_string()));
        // Empty ID should fail during execution
        assert!(result.is_err());
    }
}
