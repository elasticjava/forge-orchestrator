use indicatif::{ProgressBar, ProgressStyle};

/// Shared spinner style used by multiple CLI commands.
pub fn spinner_style() -> ProgressStyle {
    let ticks = [
        "\u{280b}", "\u{2819}", "\u{2839}", "\u{2838}", "\u{283c}", "\u{2834}", "\u{2826}",
        "\u{2827}", "\u{2807}", "\u{280f}", " ",
    ];

    ProgressStyle::with_template("  {spinner:.cyan} {msg}")
        .unwrap_or_else(|_| ProgressStyle::default_spinner())
        .tick_strings(&ticks)
}

/// Create a new spinner with the shared style.
pub fn new_spinner(msg: &str) -> ProgressBar {
    let sp = ProgressBar::new_spinner();
    sp.set_style(spinner_style());
    sp.set_message(msg.to_string());
    sp.enable_steady_tick(std::time::Duration::from_millis(80));
    sp
}

/// Finish spinner and print message to stdout (spinner output is unreliable in non-TTY).
pub fn finish_spinner(sp: ProgressBar, msg: &str) {
    sp.finish_and_clear();
    println!("  {msg}");
}

/// Truncate a string to a maximum length, appending "..." if truncated.
pub fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}...", &s[..max.saturating_sub(3)])
    }
}
