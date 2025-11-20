# NukeIt: Secure File Deletion Tool

![SecureShredder Logo](https://via.placeholder.com/150/000000/FFFFFF?text=🔐+SecureShredder)

**SecureShredder** is a cross-platform, open-source application for securely deleting files using military-grade data sanitization methods. It ensures that deleted files cannot be recovered, even with advanced forensic tools.

---

## 📌 Features

- **Multiple Shredding Methods**:
  - **NIST 800-88** (3 passes): Fast and effective.
  - **DoD 5220.22-M** (7 passes): Military-grade standard.
  - **Gutmann** (35 passes): Maximum security.
- **Drag-and-Drop Interface**: Intuitive UI for easy file selection.
- **Real-Time Progress Tracking**: Visual feedback during deletion.
- **Irreversible Deletion**: Files are overwritten with random data and renamed before deletion.
- **Cross-Platform**: Works on Windows, macOS, and Linux.

---

## 🛠️ Installation

### Prerequisites
- **Rust** (latest stable version)
- **Cargo** (Rust package manager)

### Build from Source
1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/SecureShredder.git
   cd SecureShredder
   ```
2. Build the application:
   ```bash
   cargo build --release
   ```
3. Run the application:
   ```bash
   cargo run --release
   ```
   Or execute the binary directly:
   ```bash
   ./target/release/secure_shredder
   ```

### Pre-Built Binaries (Coming Soon)
- Download the latest release for your platform from the [Releases](https://github.com/Spider4Tech/NukeIt/releases) page.

---

## 🚀 Usage

### Step-by-Step Guide
1. **Launch SecureShredder**:
   Open the application. You will see a clean, modern UI.

2. **Select a File**:
   - Drag and drop a file into the designated area.
   - Or click **"Browse"** to manually select a file.

3. **Choose a Shredding Method**:
   - **NIST 800-88**: Fast and secure.
   - **DoD 5220.22-M**: Military-grade security.
   - **Gutmann**: Maximum security (35 passes).

4. **Confirm Deletion**:
   - Click **"Secure Delete"**.
   - Confirm the action in the pop-up window. **This action is irreversible!**

5. **Monitor Progress**:
   - The progress bar shows the current pass and overall progress.
   - Once completed, the file is permanently deleted.

---

## 🔒 Security Details

### How SecureShredder Works
1. **Overwriting**:
   - The selected file is overwritten with random data or specific patterns (depending on the method).
   - This prevents data recovery using file carving or forensic tools.

2. **Renaming and Deletion**:
   - After overwriting, the file is renamed to a random string.
   - The renamed file is then deleted, ensuring no traces remain.

3. **Methods**:
   - **NIST 800-88**: 3 passes of random data.
   - **DoD 5220.22-M**: 7 passes (alternating patterns and random data).
   - **Gutmann**: 35 passes for maximum security.

---

## ⚠️ Warnings
- **Irreversible Action**: Files deleted with SecureShredder **cannot** be recovered.
- **SSD/Flash Drives**: Due to wear-leveling, secure deletion may not be 100% effective on SSDs. For SSDs, use built-in secure erase commands (e.g., `ATA Secure Erase`).

---

## 📂 Project Structure
```
SecureShredder/
├── src/
│   ├── main.rs          # Main application logic
│   ├── shred.rs         # Shredding algorithms
│   └── ui.rs            # User interface
├── Cargo.toml           # Rust dependencies
├── README.md            # This file
└── LICENSE              # License (MIT/Apache/GPL)
```

---

## 🤝 Contributing
Contributions are welcome! Here’s how you can help:
1. **Report Bugs**: Open an issue on GitHub.
2. **Suggest Features**: Share your ideas.
3. **Submit Pull Requests**: Fix bugs or add features.

### Development Setup
1. Fork the repository.
2. Create a feature branch:
   ```bash
   git checkout -b feature/your-feature
   ```
3. Commit your changes:
   ```bash
   git commit -m "Add your feature"
   ```
4. Push to the branch:
   ```bash
   git push origin feature/your-feature
   ```
5. Open a Pull Request.

---

## 📜 License
This project is licensed under the **MIT License**. See the [LICENSE](LICENSE) file for details.

---

## 📧 Contact
For questions or feedback, reach out:
- **Email**: your.email@example.com
- **GitHub**: [@Spider4Tech](https://github.com/Spider4Tech)
