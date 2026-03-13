# Research: M3U8 Core Download

**Feature**: 001-m3u8-core-download
**Date**: 2026-02-05

## 1. M3U8/HLS 格式规范

### Decision
遵循 RFC 8216 (HTTP Live Streaming) 规范解析 M3U8 文件。

### Rationale
- RFC 8216 是 HLS 的正式标准
- 支持 Media Playlist 和 Master Playlist 两种类型
- 定义了加密标签 (`#EXT-X-KEY`) 的标准格式

### Key Tags to Support

| Tag | Purpose | Priority |
|-----|---------|----------|
| `#EXTM3U` | 文件标识 | Required |
| `#EXT-X-VERSION` | 协议版本 | Required |
| `#EXTINF` | 片段时长 | Required |
| `#EXT-X-KEY` | 加密信息 | P3 |
| `#EXT-X-STREAM-INF` | Master Playlist 变体 | P1 |
| `#EXT-X-ENDLIST` | 播放列表结束标记 | Required |
| `#EXT-X-MEDIA-SEQUENCE` | 片段序号起始值 | Required |

### Alternatives Considered
- 自定义简化解析：放弃，因为会遗漏边界情况
- 使用现有 m3u8 库：考虑 `m3u8-rs` crate

---

## 2. Rust HTTP Client 选型

### Decision
使用 `reqwest` 作为 HTTP 客户端。

### Rationale
- 最成熟的 Rust HTTP 客户端
- 原生支持 async/await (tokio)
- 支持自定义 headers、cookies、重定向
- 支持连接池和 keep-alive

### Key Features Needed
- [x] Async requests
- [x] Custom headers (for authentication)
- [x] Timeout configuration
- [x] TLS support
- [x] Streaming response body

### Alternatives Considered
- `hyper`: 太底层，需要自己处理重定向、cookies
- `ureq`: 同步阻塞，不适合并发下载
- `surf`: 社区活跃度下降

---

## 3. 并发下载策略

### Decision
使用 `tokio::sync::Semaphore` 控制并发数，每个片段一个 task。

### Rationale
- Semaphore 简洁地限制同时运行的任务数
- 每片段独立 task 便于错误隔离和重试
- tokio 的 task 轻量，10000 个片段也不会有问题

### Implementation Pattern
```rust
let semaphore = Arc::new(Semaphore::new(concurrency));
let tasks: Vec<_> = segments.iter().map(|seg| {
    let permit = semaphore.clone().acquire_owned();
    tokio::spawn(async move {
        let _permit = permit.await?;
        download_segment(seg).await
    })
}).collect();
```

### Alternatives Considered
- Thread pool: 不如 async 高效
- Channel-based worker pool: 复杂度更高，无明显优势
- `futures::stream::buffer_unordered`: 可行但 Semaphore 更直观

---

## 4. 断点续传实现

### Decision
使用 JSON 文件记录会话状态，存储在临时目录。

### Rationale
- JSON 易于调试和人工干预
- 无需引入数据库依赖
- 文件系统原子写入可保证一致性（write-then-rename）

### Session State Structure
```json
{
  "url": "https://example.com/video.m3u8",
  "output": "/path/to/output.ts",
  "segments": [
    {"index": 0, "url": "...", "status": "completed", "path": "tmp/0.ts"},
    {"index": 1, "url": "...", "status": "pending", "path": null}
  ],
  "encryption": {"method": "AES-128", "key_uri": "...", "iv": "..."},
  "created_at": "2026-02-05T10:00:00Z",
  "updated_at": "2026-02-05T10:05:00Z"
}
```

### Session File Location
- Default: `~/.cache/socrawler/sessions/{hash}.json`
- Hash: SHA256(m3u8_url + output_path)

### Alternatives Considered
- SQLite: 过度设计
- Binary format: 难以调试
- In-memory only: 不支持断点续传

---

## 5. AES-128 解密

### Decision
使用 `aes` + `cbc` crates 实现 AES-128-CBC 解密。

### Rationale
- Rust 生态标准加密库
- HLS 加密使用 AES-128-CBC，PKCS7 padding
- 纯 Rust 实现，无 C 依赖，跨平台

### Implementation Notes
- IV: 如 M3U8 未指定，使用 segment sequence number (big-endian 16 bytes)
- Key: 从 `#EXT-X-KEY` URI 获取，16 bytes 二进制
- 解密应在下载后、合并前进行（流式处理）

### Alternatives Considered
- OpenSSL bindings: 增加编译复杂度
- ring: 不支持 CBC 模式
- 调用 ffmpeg: 外部依赖，不符合 Simplicity 原则

---

## 6. 片段合并策略

### Decision
流式追加写入，无中间缓冲。

### Rationale
- TS 格式天然支持拼接
- 流式写入避免内存膨胀
- 按顺序写入保证播放顺序

### Implementation
```rust
let mut output = File::create(output_path)?;
for segment_path in segment_paths {
    let mut segment = File::open(segment_path)?;
    io::copy(&mut segment, &mut output)?;
    fs::remove_file(segment_path)?; // 清理临时文件
}
```

### Output Format Support
- `.ts`: 直接拼接
- `.mp4`: 需要 remux，可选依赖 ffmpeg CLI

### Alternatives Considered
- 全部加载内存再写入: 内存不可控
- 使用 ffmpeg concat: 增加依赖

---

## 7. 进度显示

### Decision
使用 `indicatif` crate 实现进度条。

### Rationale
- Rust 生态最流行的进度条库
- 支持多进度条、速度计算、ETA
- 支持静默模式（不输出）

### Progress Display Format
```
[====================            ] 45/100 (45%) 2.5 MB/s ETA: 00:30
```

### Alternatives Considered
- 自定义 ANSI 转义码: 重复造轮子
- `pbr`: 功能较弱

---

## 8. CLI 框架

### Decision
使用 `clap` v4 with derive macros。

### Rationale
- Rust 生态标准 CLI 库
- Derive macros 减少样板代码
- 自动生成 --help，支持 subcommands

### CLI Interface Design
```
socrawler <URL> [OPTIONS]

Arguments:
  <URL>  M3U8 playlist URL

Options:
  -o, --output <FILE>       Output file path [default: video.ts]
  -c, --concurrency <N>     Number of concurrent downloads [default: 5]
  -H, --header <HEADER>     Custom HTTP header (can be repeated)
  -q, --quiet               Suppress progress output
      --quality <QUALITY>   Quality selection for master playlist [default: best]
      --overwrite           Overwrite output file if exists
      --json                Output result as JSON
  -h, --help                Print help
  -V, --version             Print version
```

### Alternatives Considered
- `structopt`: 已合并入 clap v3+
- `argh`: 功能较简单
- 手动解析: 不符合 Simplicity 原则

---

## 9. 错误处理

### Decision
使用 `thiserror` 定义错误类型，`anyhow` 用于应用层。

### Rationale
- `thiserror`: 库代码定义明确错误类型
- `anyhow`: 应用代码快速处理错误链

### Error Categories
```rust
#[derive(Error, Debug)]
pub enum SocrawlerError {
    #[error("Failed to fetch URL: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("Invalid M3U8 format: {0}")]
    ParseError(String),

    #[error("Decryption failed: {0}")]
    DecryptionError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Segment download failed after {retries} retries: {url}")]
    SegmentError { url: String, retries: u32 },
}
```

---

## 10. Dependencies Summary

### Cargo.toml Dependencies
```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["stream"] }
clap = { version = "4", features = ["derive"] }
indicatif = "0.17"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "1"
anyhow = "1"
aes = "0.8"
cbc = "0.1"
sha2 = "0.10"
hex = "0.4"
dirs = "5"
url = "2"

[dev-dependencies]
wiremock = "0.6"
tokio-test = "0.4"
tempfile = "3"
assert_cmd = "2"
predicates = "3"
```

### Dependency Justification

| Dependency | Purpose | Why Needed |
|------------|---------|------------|
| tokio | Async runtime | 并发下载核心 |
| reqwest | HTTP client | 网络请求 |
| clap | CLI parsing | 命令行接口 |
| indicatif | Progress bar | 用户体验 |
| serde/json | Serialization | 会话持久化 |
| aes/cbc | Decryption | 加密视频支持 |
| thiserror/anyhow | Error handling | 错误管理 |
| wiremock | Mock HTTP server | 集成测试 |
