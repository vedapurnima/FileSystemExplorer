pub fn parse(input: &str) -> (&str, Vec<&str>) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    let cmd = parts[0];
    let args = if parts.len() > 1 { parts[1..].to_vec() } else { vec![] };
    (cmd, args)
}
