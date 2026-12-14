# RFS — Rust File System Manager

A cross-platform file management tool written in Rust.

RFS aims to provide a unified file management experience across Linux and Windows, with future support for network storage and a graphical interface.

## Features

### Current Features
- List files and directories (`ls`)
- Copy files and directories (`cp`)
- Move files and directories (`mv`)
- Remove files and directories (`rm`)
- Create directories (`mkdir`)
- Remove empty directories (`rmdir`)
- Create files (`touch`)
- File permissions and size information

### Planned Features
- Directory tree visualization (`tree`)
- Extended file information (`stat`)
- File searching (`find`)
- SMB / NAS support
- FTP / SFTP / WebDAV support
- Graphical User Interface
- Dual-pane file manager
- Background transfer queue

## Platform & Architecture Support

RFS is designed to support multiple operating systems and CPU architectures.

| Operating System | x64 (AMD64) | ARM64 (AArch64) |
|---|---|---|
| Linux | Planned / Supported builds | Planned / Supported builds |
| Windows | Planned / Supported builds | Planned / Supported builds |

> Availability depends on the binaries published in each release. Check the release assets before downloading.

## Download

Download the latest available builds from:

- [RFS Releases](https://github.com/ParsaKiani2001/rfs_filemanager/releases)
- [Version 0.1.0](https://github.com/ParsaKiani2001/rfs_filemanager/releases/tag/0.1.0)

Choose the binary matching your operating system and CPU architecture:

| Platform | Architecture |
|---|---|
| Linux | x86_64 |
| Linux | aarch64 |
| Windows | x86_64 |
| Windows | aarch64 |

Only download a platform/architecture combination when its corresponding release asset is available.

## Installation

### Linux

After downloading the appropriate Linux binary:

```bash
chmod +x rfs
./rfs help
```

To install system-wide:

```bash
sudo install -m 755 rfs /usr/local/bin/rfs
```

Then:

```bash
rfs help
```

### Windows

After downloading the Windows executable:

```powershell
.\rfs.exe
.\rfs.exe help
```

You can also add the executable's directory to your Windows `PATH` to run RFS from any terminal.

## Build from Source

Requirements:
- Rust toolchain
- Cargo

Clone the repository:

```bash
git clone https://github.com/ParsaKiani2001/rfs_filemanager.git
cd rfs_filemanager
```

Build:

```bash
cargo build --release
```

The executable will be generated under:

**Linux:**
```text
target/release/rfs
```

**Windows:**
```text
target/release/rfs.exe
```

### Cross Compilation

Rust supports cross-compilation through target triples.

Examples:

```bash
# Linux x64
rustup target add x86_64-unknown-linux-gnu

# Linux ARM64
rustup target add aarch64-unknown-linux-gnu

# Windows x64
rustup target add x86_64-pc-windows-gnu

# Windows ARM64
rustup target add aarch64-pc-windows-msvc
```

Cross-compilation may require an appropriate linker and target-specific build dependencies.

## Usage

### List files

```bash
rfs ls
rfs ls /home/user
rfs ls -a
rfs ls -p
rfs ls -s
rfs ls -aps
```

### Copy

```bash
rfs cp source.txt destination.txt
rfs cp -r source_dir destination_dir
rfs cp file1.txt file2.txt backup/
```

### Move

```bash
rfs mv source.txt destination.txt
rfs mv file1.txt file2.txt backup/
```

### Remove

```bash
rfs rm file.txt
rfs rm -r directory
rfs rm -rf directory
```

**Warning:** Be careful with recursive and force deletion commands.

### Create directories

```bash
rfs mkdir new_directory
rfs mkdir -p parent/child/directory
```

### Remove empty directories

```bash
rfs rmdir empty_directory
```

### Create files

```bash
rfs touch file.txt
```

## Roadmap

See [ROADMAP.md](ROADMAP.md) for the development plan and upcoming features.

## Contributing

Contributions are welcome.

1. Fork the repository.
2. Create a feature branch.
3. Implement and test your changes.
4. Submit a Pull Request.

## License

See [LICENSE](LICENSE) for license information.
