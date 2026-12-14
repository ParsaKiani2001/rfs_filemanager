# RFS — Rust File System Manager

[![Release](https://img.shields.io/github/v/release/ParsaKiani2001/rfs_filemanager?include_prereleases)](https://github.com/ParsaKiani2001/rfs_filemanager/releases)
[![License](https://img.shields.io/github/license/ParsaKiani2001/rfs_filemanager)](LICENSE)
[![Rust](https://img.shields.io/badge/language-Rust-orange)](https://www.rust-lang.org/)

**RFS** is a command-line file manager written in Rust, designed to provide cross-platform file management capabilities.

The project aims to support Linux and Windows, with future plans for NAS connectivity, network storage protocols, and a graphical user interface.

## Features

- [x] List files and directories
- [x] Display hidden files
- [x] Display file permissions on Unix
- [x] Display file sizes
- [x] Copy files and directories
- [x] Move and rename files
- [x] Remove files and directories
- [x] Create directories
- [x] Create files
- [ ] Directory tree visualization
- [ ] Advanced file metadata
- [ ] SMB / NAS connectivity
- [ ] FTP / SFTP support
- [ ] Graphical user interface

## Download

### Latest Release

**Current version: 0.1.0**

[Download RFS v0.1.0](https://github.com/ParsaKiani2001/rfs_filemanager/releases/tag/0.1.0)

[View all releases](https://github.com/ParsaKiani2001/rfs_filemanager/releases)

Choose the binary matching your operating system and architecture from the Assets section.

| Platform | Architecture |
|---|---|
| Linux | x86_64 |
| Windows | x86_64 |

## Installation

### Linux

Download the Linux binary from the [Releases page](https://github.com/ParsaKiani2001/rfs_filemanager/releases).

After downloading and extracting the archive, open a terminal in the extracted directory:

```bash
chmod +x rfs
./rfs help
```

To make RFS available globally:

```bash
sudo install -m 755 rfs /usr/local/bin/rfs
```

Now you can run:

```bash
rfs help
```

### Windows

Download the Windows binary from the [Releases page](https://github.com/ParsaKiani2001/rfs_filemanager/releases).

Extract the downloaded archive and open PowerShell in its directory:

```powershell
.\rfs.exe
```

To check the available commands:

```powershell
.\rfs.exe help
```

You can also add the executable's directory to your Windows PATH to run RFS from any terminal.

## Build from Source

### Requirements

- Rust
- Cargo

Install Rust from:

https://rustup.rs/

Clone the repository:

```bash
git clone https://github.com/ParsaKiani2001/rfs_filemanager.git
cd rfs_filemanager
```

Build the project:

```bash
cargo build --release
```

Run RFS:

**Linux:**

```bash
./target/release/rfs
```

**Windows:**

```powershell
.\target\release\rfs.exe
```

## Usage

General syntax:

```bash
rfs <command> [options] [arguments]
```

### 1. List Files — `ls`

List directory contents:

```bash
rfs ls
rfs ls /home/user
```

Options:

| Option | Description |
|---|---|
| `-a` | Show hidden files |
| `-p` | Show file permissions |
| `-s` | Show file sizes |

Examples:

```bash
rfs ls -a
rfs ls -p
rfs ls -s
rfs ls -aps
```

### 2. Copy Files — `cp`

```bash
rfs cp source.txt destination.txt
rfs cp -r source_directory destination_directory
```

Copy multiple files:

```bash
rfs cp file1.txt file2.txt backup/
```

Options:

| Option | Description |
|---|---|
| `-r` | Copy directories recursively |
| `-R` | Copy directories recursively |

### 3. Move Files — `mv`

```bash
rfs mv old.txt new.txt
rfs mv file.txt backup/
rfs mv file1.txt file2.txt backup/
```

### 4. Remove Files — `rm`

```bash
rfs rm file.txt
rfs rm -r directory/
rfs rm -rf directory/
```

Options:

| Option | Description |
|---|---|
| `-r` | Remove directories recursively |
| `-R` | Remove directories recursively |
| `-f` | Ignore missing targets |

**Warning:** Recursive removal permanently deletes files. Check your target paths before using `-rf`.

### 5. Create Directories — `mkdir`

```bash
rfs mkdir documents
rfs mkdir -p documents/projects/rust
```

Option:

| Option | Description |
|---|---|
| `-p` | Create parent directories when needed |

### 6. Remove Directories — `rmdir`

```bash
rfs rmdir empty_directory
```

Only empty directories can be removed.

### 7. Create Files — `touch`

```bash
rfs touch file.txt
rfs touch -p documents/projects/file.txt
```

Option:

| Option | Description |
|---|---|
| `-p` | Create parent directories when needed |

## Examples

List files with all available listing options:

```bash
rfs ls -aps
```

Copy all matching files into a backup directory (shell wildcard expansion):

```bash
rfs cp *.txt backup/
```

Move files:

```bash
rfs mv *.log logs/
```

Create a directory structure:

```bash
rfs mkdir -p projects/rust/rfs
```

## Project Roadmap

See [ROADMAP.md](ROADMAP.md) for planned features and development milestones.

Planned development includes:

- Cross-platform filesystem support
- Tree directory visualization
- SMB and NAS connections
- FTP, SFTP and WebDAV
- Graphical file manager
- Dual-pane browsing
- Background transfers and transfer queues

## Contributing

Contributions, bug reports, and feature suggestions are welcome.

1. Fork the repository.
2. Create a feature branch.
3. Make your changes.
4. Test your implementation.
5. Submit a Pull Request.

## Releases

RFS follows Semantic Versioning:

```text
MAJOR.MINOR.PATCH
```

See all published versions:

https://github.com/ParsaKiani2001/rfs_filemanager/releases

## License

See the [LICENSE](LICENSE) file.

---

**RFS — A Cross-Platform File Management System Built with Rust.**
