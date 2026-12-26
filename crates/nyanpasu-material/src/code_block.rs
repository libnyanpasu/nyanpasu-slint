//! How `CodeBlock` divides its code, which Slint has no loop for.

/// How far apart the stops of tabs are, as in a browser.
const TAB: usize = 8;

/// The lines of `code`, with spaces for tabs. A line break at the end starts
/// no line of its own.
#[must_use]
pub fn lines(code: &str) -> Vec<String> {
    code.lines()
        .map(|line| {
            let mut column = 0;
            let mut text = String::with_capacity(line.len());
            for letter in line.chars() {
                let width = if letter == '\t' {
                    TAB - column % TAB
                } else {
                    1
                };
                if letter == '\t' {
                    text.extend(std::iter::repeat_n(' ', width));
                } else {
                    text.push(letter);
                }
                column += width;
            }
            text
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::lines;

    #[test]
    fn every_line_is_there_and_tabs_reach_their_stop() {
        assert_eq!(lines("a:\r\n\n  b\n"), ["a:", "", "  b"]);
        assert_eq!(lines("\tx\nab\ty"), ["        x", "ab      y"]);
        assert_eq!(lines(""), [""; 0]);
    }
}
