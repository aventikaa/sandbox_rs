# Linux Process Management — Notes

- **`fork()`**: Clones the parent's `task_struct` using Copy-on-Write (CoW). Returns `0` in the child and the child's PID in the parent.
- **`execvp()`**: Replaces the child's memory image with a new binary under the same PID; only returns if loading fails.
- **`waitpid()` & Zombies**: Finished children remain in the process table (`Z` / `<defunct>`) until reaped via `waitpid()`. Orphaned children are reparented to PID 1.
- **`SIGTERM` (15) vs `SIGKILL` (9)**: `SIGTERM` is catchable via `sigaction()` for graceful shutdown; `SIGKILL` is enforced by the kernel and cannot be caught (`EINVAL`).
