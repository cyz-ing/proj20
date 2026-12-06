fn main() {
    println!("Rust host smoke test ready");
}

#[cfg(test)]
mod tests {
    #[test]
    fn standard_library_is_available() {
        let bytes: Vec<u8> = Vec::from("proj20");
        assert_eq!(String::from_utf8(bytes).unwrap(), "proj20");
    }
}
