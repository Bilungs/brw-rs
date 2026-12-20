#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_paragraph() {
        let dom = parse("<p class=\"a\">halo</p>");
        // periksa tag_name == "p", atribut class == "a", anak berupa teks "halo"
    }
}
