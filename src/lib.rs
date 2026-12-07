
pub fn items_from_reader<T>(reader: impl std::io::BufRead, transform: fn(&str) -> T) -> impl Iterator<Item = T> {
    reader.lines().map(move |line| transform(&line.unwrap()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_from_reader_transforms_each_line() {
        let reader = std::io::Cursor::new("1\n2\n3\n");
        let items: Vec<i32> = items_from_reader(reader, |line| line.parse().unwrap()).collect();
        assert_eq!(items, vec![1, 2, 3]);
    }
}
