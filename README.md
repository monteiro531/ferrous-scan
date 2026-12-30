<div align="center">
  <h1>🦀 Ferrous-Scan</h1>
  <p><b>Blazingly fast, zero-dependency concurrent TCP port & latency scanner written in Rust.</b></p>

  [![Download EXE](https://shields.io)](../../releases/latest/download/ferrous-scan.exe)
  [![Download PS1](https://shields.io)](../../releases/latest/download/install.ps1)

  ![Rust](https://shields.io)
  ![Dependencies](https://shields.io)
  [![License](https://shields.io)](./LICENSE)
</div>

---

### 📥 Quick Install (Windows)

* **Standalone Executable:** Download [`ferrous-scan.exe`](../../releases/latest/download/ferrous-scan.exe) and run it directly in any terminal.
* **PowerShell One-Liner:** Run in PowerShell to install and register `ferrous-scan` in your `PATH`:
  ```powershell
  irm https://github.com | iex
  ```

---

### 💻 Usage Examples

```bash
# Scan common service ports concurrently
ferrous-scan 127.0.0.1

# Probe a specific TCP port
ferrous-scan example.com 443
```

---

### 🛡️ Security & Verification
- **Zero External Crates:** Built 100% on Rust's standard library (`std::net` & `std::thread`) — zero supply-chain risk.
- **Reproducible Builds:** Compiled directly on GitHub Actions with SHA-256 hashes published in `checksums.txt`.

---

### 📄 License
Distributed under the MIT License. See [`LICENSE`](./LICENSE).
