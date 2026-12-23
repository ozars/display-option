# display-option

A small helper for displaying `Option<T>` values.

`None` is displayed as an empty string by default.
`Some(value)` is displayed using the value’s `Display` implementation.

## Usage

```rust
use display_option::DisplayOptionExt;

let none: Option<i32> = None;
let some: Option<i32> = Some(1234);

assert_eq!(none.display().to_string(), "");
assert_eq!(some.display().to_string(), "1234");
assert_eq!(none.display().none("n/a").to_string(), "n/a");
assert_eq!(none.display().none(42).to_string(), "42");
```
