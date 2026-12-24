# Roadmap

## v0.1

- [x] Spec and shared examples
- [x] Rust
- [ ] In use in two applications

## Later

- **Python**, then **JavaScript**, when something needs them. Both as bindings to the Rust code (a native module, WebAssembly) rather than written again: changes of the clock are easy to get slightly different, and the shared examples cannot cover every date. The API is made for it: plain objects and numbers in, numbers out.
- crates.io, once the API has settled in use.

## Not planned

- Running jobs, storing when they ran, or waiting: the application does that.
- Minutes in cron expressions. Reading them hour by hour is what makes a late look harmless.
