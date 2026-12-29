# Sandbox Foundations

Foundational experiments exploring Linux process lifecycle management, systems programming in Rust, kernel namespaces, and Bubblewrap sandboxing.

## Repository Structure
- `01-linux-processes/`: C programs demonstrating `fork()`, `execvp()`, `waitpid()`, zombie observation, and `sigaction()` (`SIGTERM` vs `SIGKILL`), plus `NOTES.md`.
- `02-rust-practicals/`: Rust Cargo projects for ownership/borrowing/error handling (`ownership_basics`) and a `std::process::Command` executor (`cmd_executor`), plus `NOTES.md`.
- `03-linux-namespaces/`: Observations comparing host vs. isolated user, PID, and network namespaces via `unshare`.
- `04-bubblewrap-exploration/`: Analysis of how `bwrap` layers mount, PID, network, and session isolation.
