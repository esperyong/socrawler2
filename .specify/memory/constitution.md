<!--
Sync Impact Report
==================
Version change: N/A → 1.0.0 (Initial creation)
Modified principles: N/A (new document)
Added sections:
  - Core Principles (5 principles)
  - Technical Constraints
  - Development Workflow
  - Governance
Removed sections: N/A
Templates requiring updates:
  - .specify/templates/plan-template.md: ✅ compatible (Constitution Check section exists)
  - .specify/templates/spec-template.md: ✅ compatible (no principle-specific changes needed)
  - .specify/templates/tasks-template.md: ✅ compatible (test-first workflow supported)
Follow-up TODOs: None
-->

# socrawler Constitution

> "So I want it!" - M3U8 视频下载工具

## Core Principles

### I. CLI-First

所有功能 MUST 通过命令行接口暴露。

- 输入通过命令行参数或 stdin 接收
- 正常输出写入 stdout，错误信息写入 stderr
- 支持 JSON 输出格式用于程序化调用
- 支持人类可读格式用于交互使用
- 退出码 MUST 反映操作结果（0=成功，非0=失败）

**理由**: CLI 优先确保工具可被脚本调用、可组合、可测试，符合 Unix 哲学。

### II. Test-First (NON-NEGOTIABLE)

测试驱动开发是强制要求。

- 新功能 MUST 先写测试，测试 MUST 先失败，再实现功能
- Red-Green-Refactor 循环严格执行
- 测试覆盖：单元测试（核心逻辑）、集成测试（下载流程）、契约测试（M3U8 解析）
- 未经测试验证的代码不得合并

**理由**: 视频下载涉及网络 I/O 和文件操作，测试先行确保边界条件和错误场景被充分覆盖。

### III. Reliable Download

下载过程 MUST 具备容错和恢复能力。

- 断点续传：支持从中断处恢复下载
- 重试机制：网络错误时自动重试，指数退避策略
- 片段校验：下载完成后验证 TS 片段完整性
- 优雅降级：部分失败时提供可用输出而非完全失败
- 资源清理：异常退出时清理临时文件

**理由**: 视频文件通常较大，网络不稳定常见，可靠性直接影响用户体验。

### IV. Progress Observability

用户 MUST 能够了解下载状态。

- 实时进度：已下载片段数/总片段数、百分比
- 速度显示：当前下载速度、平均速度
- 时间估算：预计剩余时间
- 错误报告：失败片段列表、重试状态
- 静默模式：支持 `--quiet` 禁用进度输出用于脚本场景

**理由**: 视频下载耗时较长，进度可见性让用户知道程序在正常工作。

### V. Simplicity

实现 MUST 保持简洁，拒绝过度工程。

- YAGNI：不实现当前不需要的功能
- 单一职责：每个模块做好一件事
- 最小依赖：只引入必要的外部依赖
- 清晰优于聪明：代码可读性优先于"优雅"的抽象
- 三次重复再抽象：避免过早抽象

**理由**: 这是一个专注的工具，不是框架。简洁降低维护成本和 bug 风险。

## Technical Constraints

### Performance Requirements

- 并行下载：MUST 支持可配置的并发数（默认合理值，如 5-10）
- 内存效率：流式处理 TS 片段，不将整个视频加载到内存
- 合并效率：使用流式写入合并片段，避免中间文件膨胀

### Compatibility

- M3U8 格式：MUST 支持 HLS 标准 M3U8 播放列表
- 输出格式：默认输出为 .ts 或 .mp4（如支持转封装）
- 平台：优先支持 macOS/Linux，Windows 为次要目标

## Development Workflow

### Code Quality Gates

1. **所有测试通过**：PR 合并前 MUST 通过所有测试
2. **代码审查**：变更需要审查，重点关注错误处理和边界条件
3. **文档同步**：CLI 参数变更 MUST 同步更新帮助文档

### Commit Discipline

- 提交信息清晰描述变更内容
- 功能性变更与重构分开提交
- 测试与实现可同一提交，但测试代码在前

## Governance

本宪法是 socrawler 项目的最高指导原则。

- **优先级**: 宪法原则优先于其他实践指南
- **修订流程**: 原则变更需要文档说明理由，更新版本号，并检查相关模板一致性
- **版本规则**: MAJOR=原则移除/重大变更，MINOR=新增原则/扩展，PATCH=措辞澄清
- **合规检查**: 所有 PR 和设计评审 MUST 验证是否符合宪法原则

**Version**: 1.0.0 | **Ratified**: 2026-02-05 | **Last Amended**: 2026-02-05
