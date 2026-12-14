# RFS — Roadmap

RFS is intended to evolve into a cross-platform file management system built with Rust.

The project roadmap focuses on modular architecture, multi-platform support, network storage, and eventually a graphical interface.

## Phase 1 — Core CLI File Manager

- [x] Basic command-line structure
- [x] List files and directories (`ls`)
- [x] Copy files (`cp`)
- [x] Move files (`mv`)
- [x] Remove files (`rm`)
- [x] Create directories (`mkdir`)
- [x] Remove empty directories (`rmdir`)
- [x] Create files (`touch`)
- [ ] Directory tree visualization (`tree`)
- [ ] File information (`stat`)
- [ ] File searching (`find`)
- [ ] Sorting and filtering
- [ ] Improved symbolic link handling
- [ ] Better error handling

## Phase 2 — Cross-Platform Support

Build RFS for different operating systems and CPU architectures.

### Operating Systems

- [ ] Linux
- [ ] Windows

### CPU Architectures

- [ ] x64 — x86_64 / AMD64
- [ ] ARM64 — AArch64

### Platform Improvements

- [ ] Separate platform-specific implementations
- [ ] Unix permissions support
- [ ] Windows file attributes and permissions
- [ ] Platform-independent filesystem operations
- [ ] Consistent behavior across operating systems
- [ ] Automated builds for supported targets
- [ ] Test binaries on real x64 and ARM64 environments

### Initial Target Matrix

| Operating System | x64 | ARM64 |
|---|---|---|
| Linux | x86_64-unknown-linux-gnu | aarch64-unknown-linux-gnu |
| Windows | x86_64-pc-windows-msvc | aarch64-pc-windows-msvc |

Target availability and dependencies will be verified during implementation. Some targets may require cross-compilation toolchains or native build environments.

## Phase 3 — Core Architecture

Refactor the project into reusable and independent modules.

- [ ] Introduce a shared filesystem abstraction
- [ ] Separate CLI from filesystem logic
- [ ] Create common file and directory models
- [ ] Introduce unified error types
- [ ] Create provider-based architecture
- [ ] Support synchronous and asynchronous operations where appropriate
- [ ] Add unit and integration tests

Proposed structure:

```text
src/
├── main.rs
├── cli/
│   ├── mod.rs
│   └── commands/
├── core/
│   ├── mod.rs
│   ├── filesystem.rs
│   ├── entry.rs
│   └── errors.rs
├── providers/
│   ├── mod.rs
│   ├── local.rs
│   ├── smb.rs
│   ├── ftp.rs
│   ├── sftp.rs
│   └── webdav.rs
├── config/
│   ├── mod.rs
│   └── connections.rs
└── gui/
    └── mod.rs
```

## Phase 4 — Network Storage

Add support for remote filesystems.

- [ ] SMB / Windows Shares
- [ ] NAS connections
- [ ] FTP
- [ ] SFTP
- [ ] WebDAV
- [ ] Connection profiles
- [ ] Credential management
- [ ] Remote file operations
- [ ] Connection status and error handling

Example connection formats:

```text
local:///home/user
smb://nas-server/shared
sftp://192.168.1.50/home/backups
ftp://192.168.1.60/files
webdav://server.example.com/files
```

Credentials should be stored securely using the operating system's credential storage facilities rather than plain-text configuration files.

## Phase 5 — Graphical User Interface

Introduce a GUI while preserving the existing core functionality.

Potential technologies:
- GTK4 with Rust
- Tauri with Rust and React

Planned features:

- [ ] File and directory browser
- [ ] Sidebar for local and remote locations
- [ ] Dual-pane file manager
- [ ] Drag and drop
- [ ] File preview
- [ ] Context menus
- [ ] Connection manager
- [ ] Transfer progress
- [ ] Search interface
- [ ] Keyboard shortcuts

## Phase 6 — Advanced File Operations

- [ ] Transfer queue
- [ ] Background transfers
- [ ] Pause and resume
- [ ] Parallel transfers
- [ ] Transfer speed monitoring
- [ ] Checksum verification
- [ ] Conflict resolution
- [ ] Large file optimization
- [ ] Improved recovery after interrupted transfers

## Phase 7 — Extensibility

- [ ] Plugin architecture
- [ ] External filesystem providers
- [ ] Custom commands
- [ ] User-defined actions
- [ ] Configuration management
- [ ] Extension documentation

## Release Milestones

| Version | Target |
|---|---|
| 0.1.0 | Initial CLI file manager |
| 0.2.0 | Extended CLI and tree |
| 0.3.0 | Cross-platform x64 and ARM64 support |
| 0.4.0 | Core architecture and filesystem providers |
| 0.5.0 | Network storage support |
| 0.6.0 | Initial GUI |
| 0.8.0 | Advanced transfer features |
| 1.0.0 | Stable release |

These milestones are tentative and may change as development progresses.

## Design Principles

1. **Cross-platform:** Linux and Windows, with x64 and ARM64 support.
2. **Modular:** Independent components and filesystem providers.
3. **Extensible:** Easy to add new protocols and features.
4. **Secure:** Safe credential handling and predictable file operations.
5. **Efficient:** Rust performance and optimized file transfers.
6. **Maintainable:** Clear architecture, tests, and documentation.
7. **Unified:** Consistent file operations across local and remote storage.

---

RFS aims to become more than a command-line file manager: a unified, extensible file management platform.
