# display-option

A small helper for displaying `Option<T>` values.

`None` is displayed as an empty string.  
`Some(value)` is displayed using the value’s `Display` implementation.

## Usage

```rust
use display_option::OptionExt;

let none: Option<i32> = None;
let some: Option<i32> = Some(1234);

assert_eq!(none.display().to_string(), "");
assert_eq!(some.display().to_string(), "1234");
```
