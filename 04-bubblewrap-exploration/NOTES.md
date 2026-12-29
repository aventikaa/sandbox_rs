# Bubblewrap (`bwrap`) Exploration — Notes

- **Namespaces (`--unshare-all`)**: Unshares user, PID, network, IPC, UTS, and mount namespaces simultaneously without `sudo`.
- **Filesystem Isolation**: Starts from an empty `tmpfs` root and selectively bind-mounts `/usr` read-only (`--ro-bind`), hiding `/home` and host secrets.
- **Session Isolation (`--new-session`)**: Detaches from the host terminal (`setsid()`) to prevent `TIOCSTI` keystroke injection.
