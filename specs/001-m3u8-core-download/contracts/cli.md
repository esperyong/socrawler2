# CLI Interface Contract

**Feature**: 001-m3u8-core-download
**Date**: 2026-02-05

## Command Synopsis

```
socrawler [OPTIONS] <URL>
socrawler --help
socrawler --version
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `URL` | String | Yes | M3U8 playlist URL to download |

## Options

| Option | Short | Type | Default | Description |
|--------|-------|------|---------|-------------|
| `--output` | `-o` | Path | `video.ts` | Output file path |
| `--concurrency` | `-c` | Integer | `5` | Number of concurrent downloads (1-50) |
| `--header` | `-H` | String | - | Custom HTTP header (repeatable) |
| `--quiet` | `-q` | Flag | `false` | Suppress progress output |
| `--quality` | - | String | `best` | Quality selection: `best`, `worst`, or resolution like `1080p` |
| `--overwrite` | - | Flag | `false` | Overwrite output file if exists |
| `--no-resume` | - | Flag | `false` | Start fresh, ignore existing session |
| `--json` | - | Flag | `false` | Output result as JSON to stdout |
| `--help` | `-h` | Flag | - | Print help information |
| `--version` | `-V` | Flag | - | Print version information |

## Exit Codes

| Code | Meaning | Description |
|------|---------|-------------|
| 0 | Success | Download completed successfully |
| 1 | General Error | Unspecified error |
| 2 | Invalid Arguments | Invalid command-line arguments |
| 3 | Network Error | Failed to fetch URL |
| 4 | Parse Error | Invalid M3U8 format |
| 5 | Decryption Error | Failed to decrypt segments |
| 6 | IO Error | File system error |
| 7 | Partial Failure | Some segments failed (output may be incomplete) |
| 130 | Interrupted | User cancelled (Ctrl+C) |

## Output Formats

### Human-Readable (default)

#### Progress Output (stderr)
```
Parsing playlist: https://example.com/video.m3u8
Found 100 segments (10:30 total duration)
Encryption: AES-128

Downloading: [===================>          ] 65/100 (65%) 3.2 MB/s ETA: 00:45
```

#### Completion Output (stdout)
```
Download complete: /Users/julian/Downloads/video.ts
  Duration: 10:30
  Size: 450.2 MB
  Time: 2:15
```

#### Error Output (stderr)
```
Error: Failed to fetch playlist
  URL: https://example.com/video.m3u8
  Reason: Connection timeout

Use --help for usage information
```

### JSON Output (`--json`)

#### Success Response (stdout)
```json
{
  "status": "success",
  "output_path": "/Users/julian/Downloads/video.ts",
  "duration_seconds": 630,
  "file_size_bytes": 472121344,
  "segments": {
    "total": 100,
    "completed": 100,
    "failed": 0
  },
  "download_time_seconds": 135,
  "average_speed_bytes_per_second": 3497195
}
```

#### Partial Success Response (stdout)
```json
{
  "status": "partial",
  "output_path": "/Users/julian/Downloads/video.ts",
  "duration_seconds": 630,
  "file_size_bytes": 450000000,
  "segments": {
    "total": 100,
    "completed": 97,
    "failed": 3
  },
  "failed_segments": [
    {"index": 42, "url": "https://...", "error": "404 Not Found"},
    {"index": 67, "url": "https://...", "error": "Connection reset"},
    {"index": 89, "url": "https://...", "error": "Timeout"}
  ],
  "download_time_seconds": 140
}
```

#### Error Response (stdout)
```json
{
  "status": "error",
  "error": {
    "code": "PARSE_ERROR",
    "message": "Invalid M3U8 format: missing EXTM3U header",
    "url": "https://example.com/video.m3u8"
  }
}
```

## Usage Examples

### Basic Download
```bash
socrawler https://example.com/video.m3u8
# Output: video.ts in current directory
```

### Custom Output Path
```bash
socrawler https://example.com/video.m3u8 -o ~/Downloads/movie.ts
```

### With Authentication Headers
```bash
socrawler https://example.com/video.m3u8 \
  -H "Cookie: session=abc123" \
  -H "Referer: https://example.com"
```

### High Concurrency
```bash
socrawler https://example.com/video.m3u8 -c 20
```

### Script Integration
```bash
socrawler https://example.com/video.m3u8 --json --quiet > result.json
```

### Quality Selection (Master Playlist)
```bash
# Best quality (default)
socrawler https://example.com/master.m3u8 --quality best

# Specific resolution
socrawler https://example.com/master.m3u8 --quality 720p

# Lowest quality
socrawler https://example.com/master.m3u8 --quality worst
```

### Force Overwrite
```bash
socrawler https://example.com/video.m3u8 -o video.ts --overwrite
```

### Fresh Start (No Resume)
```bash
socrawler https://example.com/video.m3u8 --no-resume
```

## Interactive Prompts

When `--quiet` is NOT set and stdin is a TTY:

### Output File Exists
```
Output file already exists: /Users/julian/Downloads/video.ts
Overwrite? [y/N]:
```
- `y`: Overwrite and continue
- `n` or Enter: Exit with code 1

### Master Playlist Quality Selection
```
Multiple qualities available:
  1. 1080p (5000 kbps)
  2. 720p  (2500 kbps)
  3. 480p  (1000 kbps)
  4. 360p  (500 kbps)

Select quality [1-4] (default: 1):
```

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `SOCRAWLER_CACHE_DIR` | Session cache directory | `~/.cache/socrawler` |
| `SOCRAWLER_TEMP_DIR` | Temporary download directory | System temp |
| `SOCRAWLER_CONCURRENCY` | Default concurrency | `5` |
| `SOCRAWLER_TIMEOUT` | HTTP request timeout (seconds) | `30` |
| `HTTP_PROXY` | HTTP proxy URL | - |
| `HTTPS_PROXY` | HTTPS proxy URL | - |
| `NO_COLOR` | Disable colored output | - |

## Signals

| Signal | Behavior |
|--------|----------|
| SIGINT (Ctrl+C) | Graceful shutdown: save session, exit 130 |
| SIGTERM | Same as SIGINT |
| SIGPIPE | Ignore (continue on broken pipe) |
