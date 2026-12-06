# 🦀 Rust Security & Offensive Tooling

A collection of Rust programming modules ranging from language fundamentals to security tools and offensive development concepts.

## 📂 Repository Contents

* **`Basic.rs`** — Core Rust syntax, variables, and control flow basics.
* **`Data.rs`** — Data types, structures, and memory handling in Rust.
* **`cracker.rs`** — A fast, command-line SHA-1 dictionary hash cracker built using the `sha1` and `hex` crates.

---

## 🔐 SHA-1 Hash Cracker (`cracker.rs`)

A lightweight CLI tool that performs a dictionary attack against a target SHA-1 hash using a provided wordlist.

### Prerequisites
* [Rust & Cargo](https://rust-lang.org) installed on your system.

### Setup & Installation

Because `cracker.rs` relies on external crates (`sha1` and `hex`), initialize a Cargo project to build and run it:

1. **Clone the repository:**
   ```bash
   git clone https://github.com
   cd Rust-
   ```

2. **Initialize a Cargo project and move the source file:**
   ```bash
   cargo init sha1_cracker
   cp cracker.rs sha1_cracker/src/main.rs
   cd sha1_cracker
   ```

3. **Add dependencies to `Cargo.toml`:**
   ```toml
   [dependencies]
   sha1 = "0.10"
   hex = "0.4"
   ```

### Usage

Run the cracker by passing a wordlist file and a 40-character SHA-1 hash:

```bash
cargo run --release -- <wordlist.txt> <sha1_hash>
```

#### Example
```bash
cargo run --release -- wordlist.txt b7a875fc1ea228b9061041b7cec4bd3c52ab3ce3
```

**Output:**
```text
Password found: letmein
```

---

## ⚠️ Disclaimer
This repository is created strictly for **educational purposes and authorized security research**. Do not use these tools against systems or data you do not have explicit permission to test.
