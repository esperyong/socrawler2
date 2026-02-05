# Tasks: M3U8 Core Download

**Input**: Design documents from `/specs/001-m3u8-core-download/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Included per Constitution Principle II (Test-First is NON-NEGOTIABLE)

**Organization**: Tasks grouped by user story for independent implementation and testing

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: US1/US2/US3 mapping to user stories from spec.md
- Exact file paths included in all tasks

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and Rust toolchain setup

- [ ] T001 Initialize Rust project with `cargo init --name socrawler` in repository root
- [ ] T002 Configure Cargo.toml with dependencies from research.md in Cargo.toml
- [ ] T003 [P] Create src/lib.rs with module declarations
- [ ] T004 [P] Create src/main.rs with minimal async main function
- [ ] T005 [P] Configure rustfmt.toml and clippy.toml for code style
- [ ] T006 Create directory structure: src/cli/, src/models/, src/services/
- [ ] T007 Create tests directory structure: tests/fixtures/, tests/unit/, tests/integration/, tests/contract/

**Checkpoint**: `cargo build` compiles successfully, `cargo test` runs (no tests yet)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that ALL user stories depend on

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

### Error Types & Configuration

- [ ] T008 Define error types with thiserror in src/error.rs
- [ ] T009 [P] Create configuration module for environment variables in src/config.rs

### CLI Framework

- [ ] T010 Create CLI argument parser with clap derive in src/cli/mod.rs
- [ ] T011 [P] Create CLI args struct matching contracts/cli.md in src/cli/args.rs
- [ ] T012 Implement exit codes enum matching contracts/cli.md in src/cli/exit_codes.rs

### Shared Models (used by multiple stories)

- [ ] T013 [P] Create Segment struct in src/models/segment.rs
- [ ] T014 [P] Create SegmentStatus enum in src/models/segment.rs
- [ ] T015 [P] Create M3U8Playlist struct in src/models/playlist.rs
- [ ] T016 [P] Create Variant struct for Master Playlist in src/models/playlist.rs
- [ ] T017 Create models module exports in src/models/mod.rs

### HTTP Client Setup

- [ ] T018 Create HTTP client wrapper with custom headers support in src/services/http.rs

### Test Fixtures

- [ ] T019 [P] Create simple.m3u8 test fixture (10 segments, no encryption) in tests/fixtures/simple.m3u8
- [ ] T020 [P] Create master.m3u8 test fixture (3 variants) in tests/fixtures/master.m3u8
- [ ] T021 [P] Create encrypted.m3u8 test fixture (AES-128) in tests/fixtures/encrypted.m3u8

**Checkpoint**: Foundation ready - `cargo build` passes, test fixtures in place

---

## Phase 3: User Story 1 - 下载普通 M3U8 视频 (Priority: P1) 🎯 MVP

**Goal**: Parse M3U8, parallel download TS segments, merge into single video file

**Independent Test**: `socrawler https://example.com/simple.m3u8 -o video.ts` produces playable video

### Tests for User Story 1 ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [ ] T022 [P] [US1] Unit test for M3U8 parser (simple playlist) in tests/unit/parser_test.rs
- [ ] T023 [P] [US1] Unit test for M3U8 parser (master playlist) in tests/unit/parser_test.rs
- [ ] T024 [P] [US1] Unit test for URL resolution (relative/absolute) in tests/unit/parser_test.rs
- [ ] T025 [P] [US1] Integration test for download workflow with mock server in tests/integration/download_test.rs
- [ ] T026 [P] [US1] Contract test for CLI basic usage in tests/contract/cli_test.rs
- [ ] T027 [P] [US1] Contract test for --help output in tests/contract/cli_test.rs
- [ ] T028 [P] [US1] Contract test for exit codes in tests/contract/cli_test.rs

### Implementation for User Story 1

- [ ] T029 [US1] Implement M3U8 parser (EXTM3U, EXTINF, EXT-X-VERSION) in src/services/parser.rs
- [ ] T030 [US1] Implement Master Playlist parsing (EXT-X-STREAM-INF) in src/services/parser.rs
- [ ] T031 [US1] Implement URL resolution for relative segment URIs in src/services/parser.rs
- [ ] T032 [US1] Implement parallel downloader with Semaphore in src/services/downloader.rs
- [ ] T033 [US1] Implement single segment download with retry logic in src/services/downloader.rs
- [ ] T034 [US1] Implement progress display with indicatif in src/services/progress.rs
- [ ] T035 [US1] Implement segment merger (stream copy) in src/services/merger.rs
- [ ] T036 [US1] Integrate parser → downloader → merger in src/lib.rs
- [ ] T037 [US1] Wire CLI to library and implement main workflow in src/main.rs
- [ ] T038 [US1] Implement graceful shutdown on Ctrl+C in src/main.rs
- [ ] T039 [US1] Implement JSON output format (--json flag) in src/cli/output.rs

**Checkpoint**: User Story 1 complete - basic download works end-to-end

---

## Phase 4: User Story 2 - 断点续传 (Priority: P2)

**Goal**: Resume interrupted downloads from last position

**Independent Test**: Interrupt download at 50%, resume with same command, continues from 50%

### Tests for User Story 2 ⚠️

- [ ] T040 [P] [US2] Unit test for session ID calculation in tests/unit/session_test.rs
- [ ] T041 [P] [US2] Unit test for session save/load in tests/unit/session_test.rs
- [ ] T042 [P] [US2] Unit test for segment status tracking in tests/unit/session_test.rs
- [ ] T043 [P] [US2] Integration test for resume workflow in tests/integration/resume_test.rs

### Implementation for User Story 2

- [ ] T044 [US2] Create DownloadSession struct in src/models/session.rs
- [ ] T045 [US2] Create SessionState enum in src/models/session.rs
- [ ] T046 [US2] Implement session ID calculation (SHA256) in src/models/session.rs
- [ ] T047 [US2] Implement session file path resolution in src/services/session.rs
- [ ] T048 [US2] Implement session save (atomic write-then-rename) in src/services/session.rs
- [ ] T049 [US2] Implement session load and validation in src/services/session.rs
- [ ] T050 [US2] Implement segment status filtering (skip completed) in src/services/downloader.rs
- [ ] T051 [US2] Integrate session management into main workflow in src/lib.rs
- [ ] T052 [US2] Implement --no-resume flag handling in src/main.rs
- [ ] T053 [US2] Update progress display to show resume status in src/services/progress.rs

**Checkpoint**: User Story 2 complete - resume works, progress shows "Resuming: X/Y completed"

---

## Phase 5: User Story 3 - 下载加密视频 (Priority: P3)

**Goal**: Download and decrypt AES-128 encrypted HLS videos

**Independent Test**: `socrawler https://example.com/encrypted.m3u8` produces playable (decrypted) video

### Tests for User Story 3 ⚠️

- [ ] T054 [P] [US3] Unit test for EXT-X-KEY parsing in tests/unit/parser_test.rs
- [ ] T055 [P] [US3] Unit test for AES-128-CBC decryption in tests/unit/decryptor_test.rs
- [ ] T056 [P] [US3] Unit test for IV derivation (from sequence number) in tests/unit/decryptor_test.rs
- [ ] T057 [P] [US3] Integration test for encrypted download in tests/integration/download_test.rs

### Implementation for User Story 3

- [ ] T058 [US3] Create EncryptionKey struct in src/models/encryption.rs
- [ ] T059 [US3] Create EncryptionMethod enum in src/models/encryption.rs
- [ ] T060 [US3] Implement EXT-X-KEY tag parsing in src/services/parser.rs
- [ ] T061 [US3] Implement key fetching (with custom headers) in src/services/decryptor.rs
- [ ] T062 [US3] Implement AES-128-CBC decryption in src/services/decryptor.rs
- [ ] T063 [US3] Implement IV derivation from segment sequence in src/services/decryptor.rs
- [ ] T064 [US3] Integrate decryption into download pipeline in src/services/downloader.rs
- [ ] T065 [US3] Add encryption info to progress display in src/services/progress.rs
- [ ] T066 [US3] Handle decryption errors with clear messages in src/error.rs

**Checkpoint**: All user stories complete - encrypted videos download and play correctly

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Quality improvements and documentation

- [ ] T067 [P] Add comprehensive --help text with examples in src/cli/args.rs
- [ ] T068 [P] Add version info (--version) in src/cli/args.rs
- [ ] T069 Implement disk space check before download in src/services/downloader.rs
- [ ] T070 Implement output file exists check with --overwrite flag in src/main.rs
- [ ] T071 [P] Add logging with structured output in src/services/logging.rs
- [ ] T072 Run clippy and fix all warnings
- [ ] T073 Run rustfmt on entire codebase
- [ ] T074 Validate quickstart.md examples work end-to-end
- [ ] T075 Build release binary and test on macOS/Linux

---

## Dependencies & Execution Order

### Phase Dependencies

```
Phase 1 (Setup)
     │
     ▼
Phase 2 (Foundational) ─── BLOCKS ALL USER STORIES
     │
     ├─────────────────┬─────────────────┐
     ▼                 ▼                 ▼
Phase 3 (US1)     Phase 4 (US2)     Phase 5 (US3)
     │                 │                 │
     └─────────────────┴─────────────────┘
                       │
                       ▼
              Phase 6 (Polish)
```

### User Story Dependencies

| Story | Depends On | Can Parallel With |
|-------|------------|-------------------|
| US1 (P1) | Phase 2 only | - |
| US2 (P2) | Phase 2 + US1 (uses downloader) | US3 after T051 |
| US3 (P3) | Phase 2 + US1 (uses downloader) | US2 after T064 |

### Within Each User Story (TDD Order)

1. Write tests (T0XX marked [P] can be parallel)
2. Verify tests FAIL
3. Implement models (marked [P] can be parallel)
4. Implement services (sequential, depends on models)
5. Integrate into main workflow
6. Verify tests PASS

---

## Parallel Opportunities

### Phase 2 Parallel Tasks

```bash
# Can run simultaneously:
T003, T004, T005  # lib.rs, main.rs, config files
T009, T011, T012  # config, args, exit codes
T013, T014, T015, T016  # all model structs
T019, T020, T021  # all test fixtures
```

### User Story 1 Tests (all parallel)

```bash
T022, T023, T024, T025, T026, T027, T028
```

### User Story 2 Tests (all parallel)

```bash
T040, T041, T042, T043
```

### User Story 3 Tests (all parallel)

```bash
T054, T055, T056, T057
```

---

## Implementation Strategy

### MVP First (Recommended)

1. Complete Phase 1: Setup (T001-T007)
2. Complete Phase 2: Foundational (T008-T021)
3. Complete Phase 3: User Story 1 (T022-T039)
4. **STOP and VALIDATE**: Run `cargo test`, try real M3U8 URL
5. **MVP DELIVERED**: Basic download works!

### Incremental Delivery

| Milestone | Tasks | Deliverable |
|-----------|-------|-------------|
| M1: MVP | T001-T039 | Basic M3U8 download |
| M2: Resume | T040-T053 |断点续传 |
| M3: Encryption | T054-T066 | AES-128 支持 |
| M4: Release | T067-T075 | Production ready |

---

## Notes

- [P] tasks = different files, no dependencies, safe to parallelize
- [US1/US2/US3] = maps to user stories for traceability
- TDD: Write failing tests BEFORE implementation
- Commit after each task or logical group
- Total tasks: 75
  - Setup: 7
  - Foundational: 14
  - US1: 18 (7 tests + 11 impl)
  - US2: 14 (4 tests + 10 impl)
  - US3: 13 (4 tests + 9 impl)
  - Polish: 9
