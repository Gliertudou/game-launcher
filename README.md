# 🎮 Game Launcher

一款基于 Tauri v2 + Vue 3 + TypeScript 的 Windows 桌面游戏启动器，采用深空蓝玻璃拟态视觉风格。

## ✨ 功能特性

- 🎮 **游戏管理** — 添加、删除、编辑、搜索游戏
- 🚀 **一键启动** — 点击卡片即可启动游戏，记录游玩次数和最后游玩时间
- 🔍 **实时搜索** — 按名称过滤游戏列表
- 🎨 **深蓝主题** — 玻璃拟态卡片 + 深空蓝渐变背景
- ✨ **流畅动画** — 卡片入场、悬停、按压动画
- 🗄️ **本地数据库** — rusqlite 轻量存储，无需联网
- 📦 **NSIS 安装包** — 一键安装，自动创建桌面快捷方式
- 🔎 **自动扫描** — 一键扫描 Windows 已安装游戏（Registry 查询）
- 🖼️ **图标提取** — 自动从游戏 exe 提取图标
- 🖥️ **管理员权限** — 支持需要管理员权限的游戏自动提权启动
- 📁 **文件选择器** — 集成原生文件选择对话框

## 🛠️ 技术栈

| 层级 | 技术 |
|------|------|
| 桌面框架 | Tauri v2 |
| 前端框架 | Vue 3 + TypeScript |
| 构建工具 | Vite |
| 包管理器 | pnpm |
| 后端语言 | Rust |
| 本地数据库 | rusqlite (bundled SQLite) |
| Windows API | windows crate (ExtractAssociatedIconW, ShellExecuteW) |
| 打包格式 | NSIS |

## 📁 项目结构

```
game-launcher/
├── index.html                  # Vite 入口 HTML
├── package.json                # Node.js 项目配置
├── vite.config.ts              # Vite 构建配置
├── tsconfig.json               # TypeScript 根配置
├── tsconfig.app.json           # TypeScript 应用配置
├── tsconfig.node.json          # TypeScript Node 配置
│
├── public/                     # 静态资源
│   └── vite.svg
│
├── src/                        # Vue 前端源码
│   ├── main.ts                 # 应用入口
│   ├── App.vue                 # 主页组件（工具栏 + 卡片网格 + 弹窗 + Toast）
│   ├── env.d.ts                # TypeScript 类型声明
│   ├── styles/
│   │   └── theme.css           # 深蓝配色 CSS 变量
│   ├── components/
│   │   ├── AddGameDialog.vue   # 添加/编辑游戏对话框
│   │   └── InstalledGamesScanner.vue  # 已安装游戏扫描器
│   └── types/
│       └── index.ts             # TypeScript 类型定义
│
└── src-tauri/                  # Tauri v2 Rust 后端
    ├── Cargo.toml              # Rust 依赖配置
    ├── build.rs                # Tauri 构建脚本
    ├── tauri.conf.json         # Tauri 核心配置
    ├── capabilities/
    │   └── default.json        # 权限声明
    ├── icons/                  # 应用图标（全平台）
    └── src/
        ├── main.rs             # 程序入口（管理员权限检测）
        ├── lib.rs              # Tauri 命令注册 + setup 初始化
        ├── db.rs               # 数据库模块（建表 + CRUD + 迁移）
        ├── scanner.rs          # Windows 已安装游戏扫描器
        └── icon.rs             # exe 图标提取器（原生 + PowerShell 备用）
```

## 🚀 快速开始

### 环境要求

- [Node.js](https://nodejs.org/) >= 18
- [pnpm](https://pnpm.io/) >= 8
- [Rust](https://rustup.rs/) >= 1.70
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)（C++ 桌面开发工作负载）

### 安装依赖

```bash
# 前端依赖
pnpm install

# Rust 依赖（首次编译时自动下载）
cd src-tauri
cargo check
cd ..
```

### 开发模式

```bash
pnpm tauri dev
```

### 构建安装包

```bash
pnpm tauri build
```

构建产物位于 `src-tauri/target/release/bundle/nsis/`。

## 🎨 主题配色

| 变量 | 值 | 用途 |
|------|-----|------|
| `--bg-primary` | `#080d1f` | 主背景色 |
| `--bg-secondary` | `#101630` | 次级背景色 |
| `--bg-card` | `#141a35` | 卡片背景色 |
| `--accent` | `#3b82f6` | 主题强调色 |
| `--text-primary` | `#e2e8f0` | 主文字色 |
| `--text-secondary` | `#94a3b8` | 次级文字色 |

## 📡 Tauri 命令

| 命令 | 参数 | 返回值 | 说明 |
|------|------|--------|------|
| `add_game` | `name`, `exePath`, `coverPath?`, `category?` | `String` | 添加游戏（可选封面路径和分类） |
| `get_games` | — | `Game[]` | 获取所有游戏（含游玩统计） |
| `delete_game` | `id` | `String` | 删除游戏 |
| `update_game` | `id`, `name`, `exePath`, `coverPath?`, `category?` | `String` | 更新游戏信息 |
| `launch_game` | `gameId`, `exePath` | `String` | 启动游戏并记录游玩次数 |
| `scan_games` | — | `InstalledGame[]` | 扫描 Windows 已安装游戏 |
| `extract_icon` | `exePath`, `size?` | `String` | 提取 exe 图标（Base64 PNG） |
| `relaunch_as_admin` | — | `String` | 以管理员权限重启应用 |
| `pick_exe_file` | — | `String \| null` | 打开文件选择对话框 |

## 🗄️ 数据库 Schema

```sql
CREATE TABLE IF NOT EXISTS games (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    exe_path TEXT NOT NULL,
    cover_path TEXT,
    category TEXT,
    play_count INTEGER DEFAULT 0,
    last_played TEXT
);
```

## 🔐 管理员权限

应用支持以管理员权限运行，适用于需要提升权限的游戏。通过 `relaunch_as_admin` 命令可以一键以管理员权限重启应用。

## 📄 License

MIT
