# RFS — Project Roadmap

**RFS** is a cross-platform file management system written in Rust.

The goal is to evolve RFS from a command-line file manager into a modular file management platform supporting local storage, network storage, and a graphical user interface.

---

## Project Vision

RFS aims to provide a unified file management experience across Linux and Windows, with support for:

- Local filesystem management
- Directory tree visualization
- Network storage and NAS connections
- Multiple file transfer protocols
- Graphical user interface
- Extensible storage providers

## Development Roadmap

### Phase 1 — Core CLI File Manager

**Goal:** Build a reliable command-line file management tool.

- [x] Initial Rust project
- [x] `ls` — List directory contents
- [x] `cp` — Copy files and directories
- [x] `mv` — Move and rename files
- [x] `rm` — Remove files and directories
- [x] `mkdir` — Create directories
- [x] `rmdir` — Remove empty directories
- [x] `touch` — Create files
- [ ] `pwd` — Display working directory
- [ ] `tree` — Display directory structures
- [ ] `stat` — Display file metadata
- [ ] `find` — Search files and directories
- [ ] Improved permissions and metadata support
- [ ] Human-readable file sizes
- [ ] Sorting by name, size, and modification time
- [ ] Symbolic link handling
- [ ] Better error handling and validation

### Phase 2 — Cross-Platform Support

**Goal:** Ensure consistent behavior across Linux and Windows.

- [ ] Linux support
- [ ] Windows support
- [ ] Platform-specific filesystem abstractions
- [ ] Cross-platform path handling
- [ ] Platform-specific permissions and metadata
- [ ] Symbolic link compatibility
- [ ] Windows ACL support
- [ ] Cross-platform automated tests
- [ ] Release binaries for Linux and Windows

### Phase 3 — Core Architecture

**Goal:** Separate filesystem operations from CLI commands and prepare for network storage.

- [ ] Introduce a shared filesystem abstraction
- [ ] Design a unified `FileSystem` interface
- [ ] Implement a local filesystem provider
- [ ] Introduce common file and directory metadata models
- [ ] Standardize filesystem errors
- [ ] Add asynchronous I/O support where needed
- [ ] Separate CLI, Core, and Provider layers
- [ ] Provider registration and lifecycle management

### Phase 4 — Network Storage and NAS

**Goal:** Connect to remote storage systems through a unified interface.

- [ ] SMB / Windows Network Shares
- [ ] NAS connectivity
- [ ] FTP support
- [ ] SFTP support
- [ ] WebDAV support
- [ ] Remote directory browsing
- [ ] Remote file upload and download
- [ ] Remote file and directory operations
- [ ] Connection profiles
- [ ] Secure credential storage
- [ ] Connection testing and error recovery

**Planned storage URI examples:**

```text
local:///home/user/documents
smb://nas-server/shared
sftp://192.168.1.50/home/backups
ftp://192.168.1.60/files
webdav://storage.example.com/remote.php/webdav
```

### Phase 5 — Graphical User Interface

**Goal:** Provide a modern graphical file management experience.

Potential technologies:
- GTK4 with Rust
- Tauri with React and Rust

Planned features:

- [ ] Main application window
- [ ] File and directory browser
- [ ] Directory Tree View
- [ ] Dual-pane file manager
- [ ] Drag and Drop
- [ ] File previews
- [ ] Context menus
- [ ] File properties dialog
- [ ] Connection manager
- [ ] NAS and remote storage browser
- [ ] Dark and light themes
- [ ] Keyboard shortcuts
- [ ] Search interface

### Phase 6 — Advanced File Operations

**Goal:** Improve performance and provide advanced file transfer capabilities.

- [ ] Multi-file transfer queue
- [ ] Parallel transfers
- [ ] Transfer progress monitoring
- [ ] Transfer speed monitoring
- [ ] Pause and resume transfers
- [ ] Conflict resolution
- [ ] File integrity verification
- [ ] Checksum support
- [ ] Large file handling
- [ ] Recursive search across storage providers
- [ ] Background operations
- [ ] Transfer history

### Phase 7 — Extensibility and Ecosystem

**Goal:** Make RFS extensible and suitable for future integrations.

- [ ] Plugin architecture
- [ ] Custom storage providers
- [ ] Provider configuration system
- [ ] CLI configuration profiles
- [ ] Logging and diagnostics
- [ ] API for external integrations
- [ ] Documentation and developer guides
- [ ] Packaging and installation support

---

## Proposed Project Structure

```text
rfs/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── ROADMAP.md
├── LICENSE
├── src/
│   ├── main.rs
│   ├── cli/
│   │   ├── mod.rs
│   │   └── commands/
│   ├── core/
│   │   ├── mod.rs
│   │   ├── filesystem.rs
│   │   ├── entry.rs
│   │   └── errors.rs
│   ├── providers/
│   │   ├── mod.rs
│   │   ├── local.rs
│   │   ├── smb.rs
│   │   ├── ftp.rs
│   │   ├── sftp.rs
│   │   └── webdav.rs
│   ├── config/
│   │   ├── mod.rs
│   │   └── connections.rs
│   └── gui/
│       └── mod.rs
└── tests/
```

*This is a proposed future structure. Modules will be introduced incrementally as the project evolves.*

---

## Release Strategy

RFS follows Semantic Versioning:

```text
MAJOR.MINOR.PATCH
```

| Version | Description |
|---|---|
| `0.1.0` | Initial CLI release |
| `0.2.0` | Extended CLI and Tree support |
| `0.3.0` | Cross-platform improvements |
| `0.4.0` | Core and Provider architecture |
| `0.5.0` | Initial network storage support |
| `0.6.0` | Initial GUI |
| `0.8.0` | Advanced transfer capabilities |
| `1.0.0` | First stable release |

Release milestones are tentative and may change based on development priorities.

---

## Design Principles

1. **Cross-platform:** Support Linux and Windows with consistent behavior.
2. **Modular:** Keep the Core independent from individual storage providers.
3. **Extensible:** Make it possible to introduce new storage protocols.
4. **Secure:** Protect credentials and remote connections.
5. **Efficient:** Support large directories and large file transfers.
6. **Maintainable:** Keep platform-specific code isolated.
7. **Unified:** Provide a consistent interface for local and remote filesystems.

---

## Current Release

**Latest Release:** `v0.1.0`

[View RFS Releases](https://github.com/ParsaKiani2001/rfs_filemanager/releases)

---

*RFS — A unified, cross-platform file management system built with Rust.*
