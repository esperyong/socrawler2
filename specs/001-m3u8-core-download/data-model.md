# Data Model: M3U8 Core Download

**Feature**: 001-m3u8-core-download
**Date**: 2026-02-05

## Entity Overview

```
┌─────────────────┐
│ DownloadSession │ (root entity - persisted to JSON)
├─────────────────┤
│ url             │
│ output_path     │
│ state           │──────────┐
│ created_at      │          │
│ updated_at      │          │
└────────┬────────┘          │
         │                   │
         │ 1:1               │ enum
         ▼                   ▼
┌─────────────────┐   ┌──────────────┐
│  M3U8Playlist   │   │ SessionState │
├─────────────────┤   ├──────────────┤
│ version         │   │ Downloading  │
│ target_duration │   │ Paused       │
│ segments[]      │   │ Completed    │
│ encryption?     │   │ Failed       │
│ is_master       │   └──────────────┘
│ variants[]      │
└────────┬────────┘
         │
         │ 1:N
         ▼
┌─────────────────┐       ┌─────────────────┐
│    Segment      │       │  EncryptionKey  │
├─────────────────┤       ├─────────────────┤
│ index           │       │ method          │
│ uri             │       │ uri             │
│ duration        │       │ iv              │
│ status          │───┐   └─────────────────┘
│ local_path?     │   │
│ error?          │   │ enum
└─────────────────┘   ▼
              ┌───────────────┐
              │ SegmentStatus │
              ├───────────────┤
              │ Pending       │
              │ Downloading   │
              │ Completed     │
              │ Failed        │
              └───────────────┘
```

## Entity Definitions

### 1. DownloadSession

根实体，代表一次下载会话。用于断点续传。

| Field | Type | Description | Validation |
|-------|------|-------------|------------|
| id | String | 会话唯一标识 (SHA256 hash) | 64 hex chars |
| url | String | M3U8 播放列表 URL | Valid URL |
| output_path | PathBuf | 输出文件路径 | Non-empty |
| playlist | M3U8Playlist | 解析后的播放列表 | - |
| state | SessionState | 会话状态 | - |
| created_at | DateTime | 创建时间 | ISO 8601 |
| updated_at | DateTime | 最后更新时间 | ISO 8601 |

**Session ID Calculation**:
```
id = SHA256(url + "|" + output_path.canonicalize())
```

### 2. M3U8Playlist

解析后的 M3U8 播放列表。

| Field | Type | Description | Validation |
|-------|------|-------------|------------|
| version | u8 | HLS 协议版本 | 1-7 |
| target_duration | f64 | 片段最大时长 (秒) | > 0 |
| media_sequence | u64 | 起始片段序号 | >= 0 |
| segments | Vec\<Segment\> | 片段列表 | Non-empty |
| encryption | Option\<EncryptionKey\> | 加密信息 | - |
| is_master | bool | 是否为 Master Playlist | - |
| variants | Vec\<Variant\> | 变体列表 (Master only) | - |
| end_list | bool | 是否有 ENDLIST 标记 | - |

### 3. Segment

单个视频片段。

| Field | Type | Description | Validation |
|-------|------|-------------|------------|
| index | u32 | 片段索引 (0-based) | >= 0 |
| uri | String | 片段 URL (相对或绝对) | Non-empty |
| duration | f64 | 片段时长 (秒) | > 0 |
| status | SegmentStatus | 下载状态 | - |
| local_path | Option\<PathBuf\> | 本地临时文件路径 | - |
| byte_size | Option\<u64\> | 下载后文件大小 | - |
| error | Option\<String\> | 失败原因 | - |
| retries | u32 | 已重试次数 | - |

### 4. EncryptionKey

AES-128 加密密钥信息。

| Field | Type | Description | Validation |
|-------|------|-------------|------------|
| method | EncryptionMethod | 加密方法 | AES-128 |
| uri | String | 密钥 URI | Valid URL |
| iv | Option\<[u8; 16]\> | 初始化向量 | 16 bytes |
| key_data | Option\<[u8; 16]\> | 实际密钥 (运行时获取) | 16 bytes |

### 5. Variant (Master Playlist)

Master Playlist 中的变体流。

| Field | Type | Description | Validation |
|-------|------|-------------|------------|
| bandwidth | u64 | 带宽 (bits/s) | > 0 |
| resolution | Option\<(u32, u32)\> | 分辨率 (width, height) | - |
| codecs | Option\<String\> | 编解码器 | - |
| uri | String | 变体 M3U8 URL | Non-empty |
| name | Option\<String\> | 显示名称 | - |

## Enums

### SessionState
```rust
pub enum SessionState {
    Downloading,  // 正在下载
    Paused,       // 已暂停 (用户中断)
    Completed,    // 全部完成
    Failed,       // 下载失败 (不可恢复)
}
```

### SegmentStatus
```rust
pub enum SegmentStatus {
    Pending,      // 等待下载
    Downloading,  // 正在下载
    Completed,    // 下载完成
    Failed,       // 下载失败 (已达最大重试)
}
```

### EncryptionMethod
```rust
pub enum EncryptionMethod {
    None,         // 无加密
    Aes128,       // AES-128-CBC
    SampleAes,    // SAMPLE-AES (不支持)
}
```

## State Transitions

### Session State Machine

```
                ┌──────────────────────────────────────┐
                │                                      │
                ▼                                      │
┌──────────┐   start   ┌─────────────┐   all done   ┌─────────────┐
│  (new)   │ ───────▶ │ Downloading │ ───────────▶ │  Completed  │
└──────────┘          └─────────────┘              └─────────────┘
                           │    ▲
                   Ctrl+C  │    │  resume
                           ▼    │
                      ┌─────────────┐
                      │   Paused    │
                      └─────────────┘
                           │
                   unrecoverable error
                           ▼
                      ┌─────────────┐
                      │   Failed    │
                      └─────────────┘
```

### Segment State Machine

```
┌─────────┐   acquire permit   ┌─────────────┐
│ Pending │ ─────────────────▶ │ Downloading │
└─────────┘                    └─────────────┘
     ▲                              │
     │                    ┌─────────┴─────────┐
     │                    │                   │
     │               success              failure
     │                    │                   │
     │                    ▼                   ▼
     │            ┌─────────────┐      retries < max?
     │            │  Completed  │        │
     │            └─────────────┘   yes  │  no
     │                                   │   │
     └───────────────────────────────────┘   │
                                             ▼
                                      ┌─────────────┐
                                      │   Failed    │
                                      └─────────────┘
```

## File Persistence

### Session File Format (JSON)

Location: `~/.cache/socrawler/sessions/{session_id}.json`

```json
{
  "id": "a1b2c3d4...",
  "url": "https://example.com/video.m3u8",
  "output_path": "/Users/julian/Downloads/video.ts",
  "state": "Paused",
  "playlist": {
    "version": 3,
    "target_duration": 10.0,
    "media_sequence": 0,
    "segments": [
      {
        "index": 0,
        "uri": "https://example.com/seg0.ts",
        "duration": 9.5,
        "status": "Completed",
        "local_path": "/tmp/socrawler/a1b2c3d4/0.ts",
        "byte_size": 1234567
      },
      {
        "index": 1,
        "uri": "https://example.com/seg1.ts",
        "duration": 10.0,
        "status": "Pending",
        "local_path": null
      }
    ],
    "encryption": {
      "method": "Aes128",
      "uri": "https://example.com/key",
      "iv": "0x00000000000000000000000000000001"
    },
    "is_master": false,
    "variants": [],
    "end_list": true
  },
  "created_at": "2026-02-05T10:00:00Z",
  "updated_at": "2026-02-05T10:05:30Z"
}
```

### Temporary Files

Location: `/tmp/socrawler/{session_id}/`

```
/tmp/socrawler/a1b2c3d4/
├── 0.ts          # 已下载片段
├── 1.ts
├── 2.ts.partial  # 正在下载的片段 (重启后删除)
└── key.bin       # 缓存的加密密钥
```

## Validation Rules

1. **URL Validation**: 必须是有效的 HTTP(S) URL
2. **Output Path**: 必须是有效的文件路径，父目录可不存在（自动创建）
3. **Segment Index**: 必须连续，从 0 开始
4. **Duration**: 必须为正数
5. **Encryption IV**: 如果提供，必须是 16 bytes 或 32 hex chars
6. **Completed Segments**: 必须有 local_path 且文件存在
