# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

**clip-history** 是一个跨平台（Windows + macOS）剪贴板历史记录管理工具，基于 Tauri 2 构建。
技术栈：Tauri 2 + React 18 + TypeScript + Vite + Tailwind CSS v4 + shadcn/ui + Zustand + SQLite (rusqlite)。

---

## 常用命令

```bash
# 开发（启动 Tauri 开发窗口，同时运行 Vite HMR）
pnpm tauri dev

# 仅运行前端 Vite 开发服务器（无 Tauri 窗口）
pnpm dev

# 运行前端单元测试
pnpm test

# 监听模式运行测试
pnpm test:watch

# 运行单个测试文件
pnpm vitest run src/stores/historyStore.test.ts

# Rust 检查（无需完整编译）
cd src-tauri && cargo check
cd src-tauri && cargo clippy

# 生产构建
pnpm tauri build

# 官网开发（website/ 是独立的 Next.js 工作空间）
cd website && pnpm dev
```

---

## 技术栈

| 层级 | 技术 |
|------|------|
| 桌面框架 | Tauri 2 |
| 前端 | React 18 + TypeScript strict mode |
| 样式 | Tailwind CSS v4 + shadcn/ui |
| 构建 | Vite（`vite build`，不经过 tsc） |
| 状态管理 | Zustand |
| 后端 | Rust，rusqlite + r2d2 连接池 |
| 数据库 | SQLite（Blob 存图片，app_config 存设置） |
| 测试 | Vitest（仅前端单元测试） |

---

## 架构概览

### 数据流

1. `clipboard/listener.rs` — 后台线程用 `arboard` 轮询剪贴板变化，SHA-2 哈希去重
2. 新条目写入 SQLite（文本直存，图片压缩为 Blob），通过 Tauri event 推送给前端
3. 前端 `historyStore.ts` 监听事件，维护列表状态；`settingsStore.ts` 管理设置
4. 用户操作（复制、删除、置顶）通过 Tauri IPC 命令调用 `commands/history.rs`

### Rust 后端模块

```
src-tauri/src/
├── lib.rs          # 应用入口：插件注册、setup、invoke_handler
├── clipboard/      # 剪贴板监听（listener.rs）和类型定义（types.rs）
├── db/             # r2d2 连接池、Schema 迁移、CRUD（mod.rs + models.rs）
├── commands/       # Tauri IPC：history.rs（历史 CRUD）、config.rs、app.rs
├── tray.rs         # 系统托盘 + 动态菜单重建（菜单不可变，需整体替换）
├── shortcut.rs     # 全局快捷键注册
├── config.rs       # app_config 表读写
└── dock.rs         # macOS 专用：窗口隐藏时同步隐藏 Dock 图标
```

### 前端结构

```
src/
├── App.tsx                  # 根组件：view 切换（history/settings）+ 更新弹窗
├── stores/                  # Zustand：historyStore.ts、settingsStore.ts
├── components/              # UI 组件（shadcn/ui 基础组件在 ui/ 子目录）
├── hooks/                   # useTheme、useToast、useUpdater
├── i18n/                    # 轻量 i18n：React Context + useTranslation hook
├── lib/tauri.ts             # 所有 Tauri IPC 调用的统一封装层
└── types/index.ts           # 前后端共享类型（ClipItem 等）
```

### 关键约束

- **IPC 命令**新增后必须在 `lib.rs` 的 `invoke_handler![]` 中注册
- **托盘菜单**不可变，每次剪贴板更新都整体重建（见 AD-006）
- **前端构建**用 `vite build` 而非 `tsc`（避免 @types/react 版本兼容问题）
- **图片**以 Blob 存入 SQLite，不落磁盘文件（见 AD-004）
- **语言偏好**存入 SQLite `app_config` 表，通过 `settingsStore` 同步

### 测试

前端单元测试用 Vitest，测试文件与被测文件同目录（`*.test.ts`）。Rust 侧无自动化测试，依赖 `cargo check` 和 `cargo clippy`。

---

## 开发规范

- 文件命名：React 组件 PascalCase，工具/钩子 camelCase，Rust 模块 snake_case
- 新功能开发前先更新 `docs/` 下对应文档，版本发布必须更新 `CHANGELOG.md`
- 分支策略：`master` 为主分支，功能开发用 `feat/xxx` 分支
- **不在 commit message 中添加 AI 签名**

---

## 发布流程

版本号需同步更新三处：`package.json`、`src-tauri/tauri.conf.json`、`CHANGELOG.md`。

```bash
git add -A && git commit -m "release: v0.1.x"
git push origin master
git tag -a v0.1.x -m "v0.1.x: 版本说明"
git push origin v0.1.x
```

推送 `v*` tag 后，GitHub Actions 自动构建 macOS ARM / macOS Intel / Windows 三个平台，生成安装包并上传到 Release，同时生成 `latest.json` 供应用内自动更新使用。

---

## 官网（website/）

独立的 Next.js 工作空间，部署到 Cloudflare Workers（opennextjs-cloudflare）。构建时会从根目录复制 `CHANGELOG.md` 并生成静态 JSON 供页面展示。与主应用完全独立，单独执行 `cd website && pnpm dev/build`。
