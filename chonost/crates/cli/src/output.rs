//! Output formatting utilities for Project Chonost CLI
//!
//! This module provides formatting functions for consistent output display.

/// Print the Chonost banner
pub fn print_banner() {
    println!(
        r#"
╔══════════════════════════════════════════════════════════════╗
║  ██████╗  ██████╗ ██████╗     ██████╗ ███████╗ ██████╗ ███╗   ███╗
║  ██╔══██╗██╔═══██╗██╔══██╗    ██╔══██╗██╔════╝██╔═══██╗████╗ ████║
║  ██████╔╝██║   ██║██║  ██║    ██████╔╝█████╗  ██║   ██║██╔████╔██║
║  ██╔══██╗██║   ██║██║  ██║    ██╔══██╗██╔══╝  ██║   ██║██║╚██╔╝██║
║  ██║  ██║╚██████╔╝██████╔╝    ██║  ██║███████╗╚██████╔╝██║ ╚═╝ ██║
║  ╚═╝  ╚═╝ ╚═════╝ ╚═════╝     ╚═╝  ╚═╝╚══════╝ ╚═════╝ ╚═╝     ╚═╝
║                        DEVELOPMENT SANDBOX
╚══════════════════════════════════════════════════════════════╝
"#
    );
}

/// Print a section header
pub fn print_section(title: &str) {
    println!();
    println!("┌{}┐", "─".repeat(58));
    println!("│ {:^56} │", title);
    println!("└{}┘", "─".repeat(58));
    println!();
}

/// Print a subsection header
pub fn print_subsection(title: &str) {
    println!();
    println!("  ╔{}╗", "═".repeat(52));
    println!("  ║ {:^52} ║", title);
    println!("  ╚{}╝", "═".repeat(52));
}

/// Print a list item with bullet
pub fn print_item(text: &str) {
    println!("  • {}", text);
}

/// Print a key-value pair
pub fn print_kv(key: &str, value: &str) {
    println!("  {:.<40} {}", format!("{}:", key), value);
}

/// Print a progress indicator
pub fn print_progress(current: usize, total: usize, message: &str) {
    let bar_length = 40;
    let progress = (current as f64 / total as f64 * bar_length as f64) as usize;
    let bar = "█".repeat(progress) + &"░".repeat(bar_length - progress);
    print!("\r  [{}] {} ({}/{})", bar, message, current, total);
    if current == total {
        println!();
    }
}

/// Print a success message
pub fn print_success(message: &str) {
    println!("  ✓ {}", message);
}

/// Print an info message
pub fn print_info(message: &str) {
    println!("  ℹ {}", message);
}

/// Print a warning message
pub fn print_warning(message: &str) {
    println!("  ⚠ {}", message);
}

/// Print an error message
pub fn print_error(message: &str) {
    println!("  ✗ {}", message);
}

/// Clear the terminal screen
pub fn clear_screen() {
    print!("\x1B[2J\x1B[H");
    std::io::Write::flush(&mut std::io::stdout()).ok();
}

/// Print a horizontal divider
pub fn print_divider(character: char, length: usize) {
    println!("{}", character.to_string().repeat(length));
}

/// Print a table row
pub fn print_table_row(cells: &[&str], widths: &[usize]) {
    let row = cells
        .iter()
        .zip(widths.iter())
        .map(|(cell, width)| format!("{:width$}", cell, width = *width))
        .collect::<Vec<_>>()
        .join(" │ ");

    println!("  │ {} │", row);
}

/// Print table header with borders
pub fn print_table_header(headers: &[&str], widths: &[usize]) {
    let separator = widths
        .iter()
        .map(|w| "─".repeat(*w))
        .collect::<Vec<_>>()
        .join("─┼─");

    println!("  ┌─{}─┐", separator);
    print_table_row(headers, widths);
    println!("  └─{}─┘", separator);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_banner() {
        // Just verify it doesn't panic
        print_banner();
    }

    #[test]
    fn test_print_section() {
        // Just verify it doesn't panic
        print_section("Test Section");
    }

    #[test]
    fn test_print_subsection() {
        // Just verify it doesn't panic
        print_subsection("Test Subsection");
    }

    #[test]
    fn test_print_divider() {
        print_divider('-', 40);
    }
}