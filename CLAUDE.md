# socrawler Development Guidelines

Auto-generated from all feature plans. Last updated: 2026-02-05

## Active Technologies

- **Language**: Rust 1.75+ (2024 edition)
- **Async Runtime**: tokio
- **HTTP Client**: reqwest
- **CLI Framework**: clap v4
- **Progress Display**: indicatif
- **Serialization**: serde + serde_json
- **Encryption**: aes + cbc
- **Error Handling**: thiserror + anyhow
- **Video Remux**: ffmpeg (外部依赖，用于 TS→MP4 转封装)

## Project Structure

```text
src/
├── main.rs              # CLI 入口
├── lib.rs               # 库入口
├── cli/                 # 命令行参数解析
├── models/              # 数据模型
└── services/            # 业务逻辑

tests/
├── fixtures/            # 测试数据
├── unit/                # 单元测试
├── integration/         # 集成测试
└── contract/            # CLI 契约测试
```

## Commands

```bash
# Build
cargo build
cargo build --release

# Test
cargo test
cargo test --lib          # 只运行单元测试
cargo test --test '*'     # 只运行集成测试

# Lint
cargo clippy
cargo fmt --check

# Run
cargo run -- https://example.com/video.m3u8
cargo run -- --help
```

## Code Style

- Follow Rust 2024 edition idioms
- Use `?` for error propagation
- Prefer `async/await` over callbacks
- Keep functions small and focused
- Write tests before implementation (TDD)

## Recent Changes

- 001-m3u8-core-download: M3U8 视频下载核心功能

<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->

./socrawler https://surrit.com/6eb10f2d-1e29-41ab-9471-f06562f94e8a/1080p/video.m3u8 -c 50 -o video3.mp4 