use serde::Serialize;
#[derive(Serialize)]
pub struct Value(pub u32);
pub fn add(a: u32, b: u32) -> Value {
    Value(a + b)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adds() {
        assert_eq!(add(1, 2).0, 3);
    }
}
