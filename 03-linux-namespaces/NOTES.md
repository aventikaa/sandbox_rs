# Linux Namespaces (`unshare`) — Notes

| Namespace | Command Flag | Host View | Isolated View |
| :--- | :--- | :--- | :--- |
| **User** | `--user --map-root-user` | Unprivileged user (`uid=1000`) | Mapped to `uid=0(root)` inside namespace without host root |
| **PID** | `--pid --fork --mount-proc` | Sees all host processes (`PID > 1`) | Process becomes `PID 1`; fresh `/proc` hides host processes |
| **Network** | `--net` | Full `eth0` interface and internet | Only `DOWN` loopback (`lo`); external network unreachable |

Inspecting `/proc/$$/ns/` confirms distinct kernel inode numbers for `user`, `pid`, and `net`.
