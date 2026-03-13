# Implementation Plan: M3U8 Core Download

**Branch**: `001-m3u8-core-download` | **Date**: 2026-02-05 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/001-m3u8-core-download/spec.md`

## Summary

实现 M3U8 视频下载工具的核心功能：解析 HLS 播放列表、并行下载 TS 片段、合并成完整视频。
支持断点续传和 AES-128 加密视频解密。使用 Rust 构建，利用 tokio 异步运行时实现高效并发下载。

## Technical Context

**Language/Version**: Rust 1.75+ (2024 edition)
**Primary Dependencies**: tokio (async runtime), reqwest (HTTP client), clap (CLI), indicatif (progress bar)
**Storage**: 文件系统（临时片段 + 会话状态 JSON）
**Testing**: cargo test + 集成测试 mock server
**Target Platform**: macOS/Linux (primary), Windows (secondary)
**Project Type**: single (CLI tool)
**Performance Goals**: 并发下载达到用户带宽 80%，100 片段合并 <10s
**Constraints**: 流式处理，内存占用 <100MB
**Scale/Scope**: 单用户 CLI 工具，处理最大 10000 片段的播放列表

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Requirement | Status |
|-----------|-------------|--------|
| I. CLI-First | 所有功能通过 CLI 暴露，支持 JSON 输出，退出码有意义 | ✅ 设计符合 |
| II. Test-First | TDD 强制，先写失败测试 | ✅ tasks.md 将按 TDD 组织 |
| III. Reliable Download | 断点续传、重试、片段校验、优雅降级 | ✅ spec 已包含 |
| IV. Progress Observability | 进度、速度、ETA、静默模式 | ✅ spec FR-004, FR-010 |
| V. Simplicity | YAGNI、单一职责、最小依赖 | ✅ 选择成熟库而非自建 |

**Gate Result**: ✅ PASSED - 所有原则满足

## Project Structure

### Documentation (this feature)

```text
specs/001-m3u8-core-download/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output (CLI interface)
└── tasks.md             # Phase 2 output (/speckit.tasks command)
```

### Source Code (repository root)

```text
src/
├── main.rs              # CLI 入口
├── cli/
│   └── mod.rs           # 命令行参数解析 (clap)
├── models/
│   ├── mod.rs
│   ├── playlist.rs      # M3U8Playlist, Segment, EncryptionKey
│   ├── task.rs          # DownloadTask, TaskStatus
│   └── session.rs       # DownloadSession (断点续传状态)
├── services/
│   ├── mod.rs
│   ├── parser.rs        # M3U8 解析器
│   ├── downloader.rs    # 并行下载器
│   ├── decryptor.rs     # AES-128 解密
│   ├── merger.rs        # 片段合并
│   └── progress.rs      # 进度显示
└── lib.rs               # 库入口 (可作为 library 使用)

tests/
├── fixtures/            # 测试用 M3U8 文件
│   ├── simple.m3u8
│   ├── master.m3u8
│   └── encrypted.m3u8
├── unit/
│   ├── parser_test.rs
│   ├── session_test.rs
│   └── decryptor_test.rs
├── integration/
│   ├── download_test.rs
│   └── resume_test.rs
└── contract/
    └── cli_test.rs      # CLI 输入输出契约测试
```

**Structure Decision**: 选择 Single project 结构。这是一个命令行工具，无需前后端分离。
模块按职责划分：models（数据结构）、services（业务逻辑）、cli（用户接口）。

## Complexity Tracking

> 无违规，无需填写。
