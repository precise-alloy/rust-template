# Performance and Ownership Notes

## 1. Memory Ownership and Borrowing (`#ownership-borrowing`)

- **Avoid `Rc` and `Arc` by default (`#avoid-rc-arc`):**
  Design data structures with clear unique ownership (`Engine` owns `Config`;
  `Report` owns `Vec<String>`) and pass shared state by immutable reference
  (`&Engine` is `Send + Sync`). Introduce `Arc` only when shared ownership across
  threads cannot be expressed with scoped borrows.
- **Prefer borrows over `.clone()` (`#prefer-borrows`):**
  Reserve `.clone()` for genuine deep copies. Accept borrowed slices (`&str`,
  `&[T]`) on hot paths and allocate owned `String`/`Vec` values only when
  constructing retained outputs.
- **Flexible parameter references (`#flexible-references`):**
  Always accept `&T`, `&[T]`, `&str`, and `Option<&T>` instead of `&Box<T>`,
  `&Vec<T>`, `&String`, or `&Option<T>` (enforced by `clippy::borrowed_box` and
  `clippy::ptr_arg`).

## 2. Iterators and Allocations (`#inputs-and-outputs`)

- **Accept iterators in library APIs (`#accept-iterators`):**
  `Engine::process<I, S>(&self, inputs: I)` accepts `impl IntoIterator<Item = S>`
  where `S: AsRef<str>` so callers can stream from slices, arrays, or filtered
  iterators without allocating an intermediate `Vec`.
- **Return iterators from read accessors (`#return-iterators`):**
  `Report::items(&self) -> impl Iterator<Item = &str>` yields borrowed string
  slices without cloning the underlying buffer.
- **Write reports directly (`#prefer-format-or-write`):**
  Use `writeln!(out, "{report}")` for `Display` output. `Report::render()`
  uses the same implementation when an owned `String` is necessary. Summary
  formatting reads only the count; detailed output streams validated items.
  The CLI moves positional arguments into a single vector so later options
  still apply to earlier items, then flushes buffered stdout explicitly.
- **Generics vs `dyn Trait` (`#generics-vs-dyn-trait`):**
  Prefer static dispatch (`impl FnOnce`, `impl IntoIterator`, `impl Write`) in
  library and CLI helpers so the compiler can inline closures and iterator steps
  without vtable indirection.
