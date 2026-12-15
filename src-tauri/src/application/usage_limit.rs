use std::time::Duration;

/// Pauses between the attempts of an agent that has no time to wait for. The last one repeats.
const BACKOFF: [Duration; 5] = [
    Duration::from_secs(2 * 60),
    Duration::from_secs(5 * 60),
    Duration::from_secs(10 * 60),
    Duration::from_secs(15 * 60),
    Duration::from_secs(15 * 60),
];

/// Gives the CLI a moment past the time that it announced.
const MARGIN: Duration = Duration::from_secs(30);

/// A weekly limit is the longest that a plan has; a longer time is more likely a misreading.
const LONGEST_RESET: Duration = Duration::from_secs(8 * 24 * 60 * 60);

/// How long to wait before asking the CLI again after it said that the plan's usage ran out.
/// `attempt` counts the times in a row that it said so, from zero.
pub fn wait_time(error: &str, now_unix_seconds: u64, attempt: usize) -> Duration {
    match reset_in(error, now_unix_seconds) {
        Some(reset) if reset <= LONGEST_RESET => reset + MARGIN,
        _ => BACKOFF[attempt.min(BACKOFF.len() - 1)],
    }
}

/// The time left for the limit to reset, when the error says it. Neither CLI has a field for it,
/// so this reads the ways that they write it: `usage limit reached|1760000000` (when it resets,
/// in Unix seconds), `quota will reset after 2h30m5s` and Google's `"retryDelay": "34s"`.
fn reset_in(error: &str, now_unix_seconds: u64) -> Option<Duration> {
    let error = error.to_lowercase();
    reset_instant(&error, now_unix_seconds).or_else(|| delay_after_marker(&error))
}

fn reset_instant(error: &str, now_unix_seconds: u64) -> Option<Duration> {
    let reset = reset_in_json_field(error).or_else(|| reset_after_pipe(error))?;
    Some(Duration::from_secs(reset.saturating_sub(now_unix_seconds)))
}

/// Claude's JSON error: `"resetsAt":"2026-12-15T18:30:00.000Z"` for the window that ran out, then
/// `"resetsAt":1797359400` in Unix seconds, then the same for each window, the weekly one too.
/// The first number is the one of the window that ran out.
fn reset_in_json_field(error: &str) -> Option<u64> {
    error
        .split("\"resetsat\":")
        .skip(1)
        .find_map(|after| unix_seconds(after.trim_start()))
}

fn reset_after_pipe(error: &str) -> Option<u64> {
    let (_, after) = error.split_once('|')?;
    unix_seconds(after)
}

fn unix_seconds(text: &str) -> Option<u64> {
    let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
    // Ten digits: seconds from 2001 to 2286. Fewer would be something else.
    if digits.len() != 10 {
        return None;
    }
    digits.parse().ok()
}

const MARKERS: [&str; 6] = [
    "reset after",
    "resets in",
    "retrydelay",
    "retry in",
    "try again in",
    "retry after",
];

fn delay_after_marker(error: &str) -> Option<Duration> {
    MARKERS.iter().find_map(|marker| {
        let (_, after) = error.split_once(marker)?;
        let start = after.find(|c: char| c.is_ascii_digit())?;
        // Only quotes, colons and spaces may come between the marker and the number.
        if !after[..start].chars().all(|c| " \":=".contains(c)) {
            return None;
        }
        parse_duration(&after[start..])
    })
}

/// `4h3m12s`, `2 hours 30 minutes`, `34.5s`: as many number and unit pairs as follow each other.
fn parse_duration(text: &str) -> Option<Duration> {
    let mut rest = text;
    let mut total = 0.0;
    let mut found = false;
    loop {
        rest = rest.trim_start_matches([' ', ',']);
        rest = rest.strip_prefix("and ").unwrap_or(rest);
        let number_end = rest
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(rest.len());
        let Ok(number) = rest[..number_end].parse::<f64>() else {
            break;
        };
        let after_number = rest[number_end..].trim_start_matches(' ');
        let unit_end = after_number
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(after_number.len());
        let seconds = match &after_number[..unit_end] {
            "h" | "hr" | "hrs" | "hour" | "hours" => 3600.0,
            "m" | "min" | "mins" | "minute" | "minutes" => 60.0,
            "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
            _ => break,
        };
        total += number * seconds;
        found = true;
        rest = &after_number[unit_end..];
    }
    // A number that does not fit a Duration is not a time.
    (found && total < 1e9).then(|| Duration::from_secs_f64(total))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_760_000_000;

    fn minutes(minutes: u64) -> Duration {
        Duration::from_secs(minutes * 60)
    }

    #[test]
    fn waits_until_the_time_that_the_limit_message_gives() {
        let at = |error: &str| wait_time(error, NOW, 0);
        assert_eq!(
            at("Claude usage limit reached|1760003600"),
            minutes(60) + MARGIN
        );
        assert_eq!(
            at("429 RESOURCE_EXHAUSTED: Your quota will reset after 2h30m5s."),
            Duration::from_secs(2 * 3600 + 30 * 60 + 5) + MARGIN
        );
        assert_eq!(
            at(r#"{"error":{"code":429,"details":[{"retryDelay": "34s"}]}}"#),
            Duration::from_secs(34) + MARGIN
        );
        assert_eq!(
            at("Rate limit hit. Try again in 1 hour and 5 minutes"),
            minutes(65) + MARGIN
        );
        assert_eq!(
            at("quota resets in 4.5 seconds"),
            Duration::from_millis(4500) + MARGIN
        );
    }

    #[test]
    fn waits_for_the_window_that_claude_says_ran_out() {
        let error = r#"You've hit your 5-hour limit · resets 3:30pm (America/Sao_Paulo): {"poolId":"plan","meterId":"five_hour","resetsAt":"2026-12-15T18:30:00.000Z","errorKind":"rate_limit","rateLimit":{"status":"rejected","resetsAt":1760003600,"rateLimitType":"five_hour","unifiedWindows":{"five_hour":{"utilization":1,"resetsAt":1760003600,"status":"rejected"},"seven_day":{"utilization":0.8,"resetsAt":1760250000,"status":"allowed_warning"}}}}"#;
        assert_eq!(wait_time(error, NOW, 0), minutes(60) + MARGIN);
    }

    #[test]
    fn a_time_already_past_only_waits_the_margin() {
        assert_eq!(wait_time("limit reached|1759990000", NOW, 0), MARGIN);
    }

    #[test]
    fn tries_again_with_longer_pauses_when_the_error_gives_no_time() {
        let error = "HTTP 429 RESOURCE_EXHAUSTED";
        let pauses: Vec<_> = (0..7)
            .map(|attempt| wait_time(error, NOW, attempt))
            .collect();
        assert_eq!(pauses[0], minutes(2));
        assert_eq!(pauses[1], minutes(5));
        assert_eq!(pauses[2], minutes(10));
        assert!(pauses[3..].iter().all(|pause| *pause == minutes(15)));
    }

    #[test]
    fn does_not_trust_a_time_that_makes_no_sense() {
        // Resets in ten years, or a number that is not a time at all.
        assert_eq!(wait_time("limit reached|4000000000", NOW, 1), minutes(5));
        assert_eq!(wait_time("quota 42|9", NOW, 0), minutes(2));
        assert_eq!(wait_time("retry in soon", NOW, 0), minutes(2));
    }
}
