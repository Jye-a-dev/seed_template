/// Gộp danh sách class Tailwind CSS, tự động loại bỏ chuỗi rỗng và khoảng trắng thừa.
pub fn cn(classes: &[&str]) -> String {
    classes
        .iter()
        .flat_map(|segment| segment.split_whitespace())
        .filter(|token| !token.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::cn;

    #[test]
    fn merges_and_trims_classes() {
        let merged = cn(&["px-4 py-2", "", "  bg-emerald-500 ", "text-white"]);
        assert_eq!(merged, "px-4 py-2 bg-emerald-500 text-white");
    }
}
