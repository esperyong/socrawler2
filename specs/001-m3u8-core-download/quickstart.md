# Quickstart: socrawler

## Prerequisites

- Rust 1.75+ installed (`rustup` recommended)
- Internet connection for downloading test videos

## Installation

### From Source

```bash
# Clone the repository
git clone https://github.com/olaparty/socrawler.git
cd socrawler

# Build release binary
cargo build --release

# Install to ~/.cargo/bin
cargo install --path .
```

### Verify Installation

```bash
socrawler --version
# socrawler 0.1.0
```

## Basic Usage

### Download a Video

```bash
# Basic download (saves as video.ts in current directory)
socrawler https://example.com/video.m3u8

# Specify output path
socrawler https://example.com/video.m3u8 -o ~/Movies/movie.ts
```

### View Progress

The tool shows real-time progress during download:

```
Parsing playlist: https://example.com/video.m3u8
Found 100 segments (10:30 total duration)

Downloading: [===================>          ] 65/100 (65%) 3.2 MB/s ETA: 00:45
```

### Resume Interrupted Downloads

If a download is interrupted (network issue or Ctrl+C), simply run the same command again:

```bash
# First attempt (interrupted)
socrawler https://example.com/video.m3u8 -o movie.ts
# ^C (interrupted at 40%)

# Resume - automatically continues from where it stopped
socrawler https://example.com/video.m3u8 -o movie.ts
# Resuming download: 40/100 segments already completed
```

### Download Protected Content

For videos requiring authentication:

```bash
socrawler https://example.com/video.m3u8 \
  -H "Cookie: session=your_session_cookie" \
  -H "Referer: https://example.com"
```

### Script Integration

Use `--json` and `--quiet` for scripting:

```bash
# Download silently and get JSON result
result=$(socrawler https://example.com/video.m3u8 --json --quiet)

# Check if successful
if echo "$result" | jq -e '.status == "success"' > /dev/null; then
    echo "Download complete!"
else
    echo "Download failed: $(echo "$result" | jq -r '.error.message')"
fi
```

## Common Options

| Option | Description |
|--------|-------------|
| `-o FILE` | Output file path |
| `-c N` | Concurrent downloads (default: 5) |
| `-H HEADER` | Add HTTP header |
| `-q` | Quiet mode (no progress) |
| `--quality Q` | Quality: best/worst/720p |
| `--overwrite` | Overwrite existing file |
| `--json` | JSON output |

## Troubleshooting

### "403 Forbidden" Error

The server requires authentication. Add appropriate headers:

```bash
socrawler URL -H "Cookie: ..." -H "Referer: ..."
```

### "Connection Timeout"

Increase timeout or reduce concurrency:

```bash
SOCRAWLER_TIMEOUT=60 socrawler URL -c 3
```

### "Partial download" (some segments failed)

Check the JSON output for failed segments:

```bash
socrawler URL --json | jq '.failed_segments'
```

### Resume Not Working

Clear the session cache and start fresh:

```bash
socrawler URL --no-resume
```

## Next Steps

- See `socrawler --help` for all options
- Check `~/.cache/socrawler/` for session data
- Report issues at https://github.com/olaparty/socrawler/issues
