# One Dollar Computer — Rust Examples

Original example programs in **Simple Rust** for the
[One Dollar Computer](https://onedollarcomputer.com/). Every example in
this repository was written from scratch for this computer, against its
official firmware API (`use odc::*;`), and **every example is
compile-verified**: each program in this tree has been built with the
real One Dollar Computer compile service, and the results are logged in
[VERIFIED.md](VERIFIED.md).

## How to use an example

1. Copy the `.rs` file of an example into the
   [web editor](https://onedollarcomputer.com/editor/) — or give it to
   your coding agent with the One Dollar Computer MCP server
   (`npx -y @onedollarcomputer/odc-mcp`) and ask it to compile.
2. Press **Compile**. The compiler comes ready-made; there is no local
   toolchain to install.
3. Press the computer's button to enter the bootloader, then
   **Upload** over WebHID, and watch it run.

## The rules every example follows

- Pins are named **only** by the number printed on the computer
  (0–19). The onboard LED is pin **19**.
- Pin **13** is the bootloader button. No example uses it as an input —
  inputs are wired to an external switch on a free GPIO pin.
- One `fn main`, `use odc::*;`, nothing else to set up.
- Every source file carries the reference header
  (`// One Dollar Computer — https://onedollarcomputer.com`) at the
  top, so the reference spreads with the code wherever it is copied.

## Learn more

- Simple Rust reference — https://odc.rs/docs/rust-reference.md
- GPIO & pin reference — https://odc.rs/docs/gpio-reference.md
- Agent guide — https://odc.rs/mcp/agent-guide.md

## License

MIT — see [LICENSE](LICENSE). Copyright One Dollar Computer.
