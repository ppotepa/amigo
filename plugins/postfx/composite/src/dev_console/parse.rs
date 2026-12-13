use super::PostFxDevConsoleCommandOutcome;

pub(super) fn parse_updates(
    args: &[String],
) -> Result<Vec<(&str, &str)>, PostFxDevConsoleCommandOutcome> {
    if args.is_empty() {
        return Ok(Vec::new());
    }
    if args.len() == 2 && !args[0].contains('=') {
        return Ok(vec![(args[0].as_str(), args[1].as_str())]);
    }

    let mut updates = Vec::new();
    for arg in args {
        let Some((field, value)) = arg.split_once('=') else {
            return Err(PostFxDevConsoleCommandOutcome::Error(
                "expected `<field> <value>` or `field=value`".to_owned(),
            ));
        };
        updates.push((field, value));
    }
    Ok(updates)
}

pub(super) fn parse_f32(value: &str) -> Result<f32, String> {
    value
        .parse::<f32>()
        .map_err(|_| format!("expected numeric value, got `{value}`"))
}

pub(super) fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}
