# Rust Practicals — Notes

- **Ownership & Borrowing (`ownership_basics`)**: Moving a struct into `archive_task()` transfers ownership so heap memory (`String`) is freed automatically on drop. `&self` is read-only; `&mut self` enforces exclusive mutation at compile time.
- **Command Executor (`cmd_executor`)**: `std::process::Command::output()` spawns child processes over OS pipes (`pipe2`) to capture `stdout`/`stderr` and separate missing-binary errors (`ErrorKind::NotFound` -> exit `127`) from non-zero child exit codes.
