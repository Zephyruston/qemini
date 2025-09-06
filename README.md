# Qemini Bulk Renamer

这是一个命令行工具，用于批量将 "Gemini" 重命名为 "Qwen"，反之亦然。

## 功能

-   递归地重命名包含 "Gemini" 或 "Qwen" 的文件名。
-   替换文件内容中的 "Gemini" 或 "Qwen" 字符串。
-   支持大小写（例如 "gemini", "Gemini", "GEMINI"）。
-   提供 "dry run" 模式，可以预览将要进行的更改，而不会实际修改任何文件。

## 安装

1.  确保你已经安装了 Rust 和 Cargo。
2.  克隆这个仓库：
    ```bash
    git clone <your-repo-url>
    cd qemini
    ```
3.  构建项目：
    ```bash
    cargo build --release
    ```
    可执行文件将会位于 `./target/release/qemini`。

## 用法

```bash
./target/release/qemini [OPTIONS]
```

### 选项

-   `-t, --to <DIRECTION>`: 重命名的方向。接受 "qwen" 或 "gemini"。 (默认: "qwen")
-   `--dry-run`: 执行试运行，不实际修改任何文件。
-   `-h, --help`: 显示帮助信息。
-   `-V, --version`: 显示版本信息。

### 示例

-   将 "Gemini" 重命名为 "Qwen" (试运行):
    ```bash
    ./target/release/qemini --to qwen --dry-run
    ```

-   将 "Qwen" 重命名为 "Gemini":
    ```bash
    ./target/release/qemini --to gemini
    ```

## 开发

项目依赖于以下 crates:
-   `anyhow`
-   `clap`
-   `walkdir`
-   `colored`

你可以使用 `cargo run` 来运行开发版本。
