# 🎮 Game Launcher

一款基于 Tauri v2 + Vue 3 + TypeScript 的 Windows 桌面游戏启动器，采用深空蓝玻璃拟态视觉风格。

## ✨ 功能特性

- 🎮 游戏管理 — 添加、删除、搜索游戏
- 🚀 一键启动 — 点击卡片即可启动游戏
- 🔍 实时搜索 — 按名称过滤游戏列表
- 🎨 深蓝主题 — 玻璃拟态卡片 + 深空蓝渐变背景
- ✨ 流畅动画 — 卡片入场、悬停、按压动画（@vueuse/motion）
- 🗄️ 本地数据库 — rusqlite 轻量存储，无需联网
- 📦 NSIS 安装包 — 一键安装，自动创建桌面快捷方式

## 🛠️ 技术栈

| 层级 | 技术 |
|------|------|
| 桌面框架 | Tauri v2 |
| 前端框架 | Vue 3 + TypeScript |
| 构建工具 | Vite |
| 包管理器 | pnpm |
| 后端语言 | Rust |
| 本地数据库 | rusqlite (bundled SQLite) |
| 动画库 | @vueuse/motion |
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
│   ├── main.ts                 # 应用入口（Vue + MotionPlugin + 主题）
│   ├── App.vue                 # 主页组件（工具栏 + 卡片网格 + 弹窗 + Toast）
│   ├── env.d.ts                # TypeScript 类型声明
│   └── styles/
│       └── theme.css           # 深蓝配色 CSS 变量
│
└── src-tauri/                  # Tauri v2 Rust 后端
    ├── Cargo.toml              # Rust 依赖配置
    ├── build.rs                # Tauri 构建脚本
    ├── tauri.conf.json         # Tauri 核心配置
    ├── capabilities/
    │   └── default.json        # 权限声明
    ├── icons/                  # 应用图标（全平台）
    └── src/
        ├── main.rs             # 程序入口
        ├── lib.rs              # Tauri 命令注册 + setup 初始化
        └── db.rs               # 数据库模块（建表 + CRUD）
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
| `add_game` | `name`, `exePath` | `String` | 添加游戏 |
| `get_games` | — | `Game[]` | 获取所有游戏 |
| `delete_game` | `id` | `String` | 删除游戏 |
| `update_game` | `id`, `name`, `exePath` | `String` | 更新游戏信息 |
| `launch_game` | `exePath` | `String` | 启动游戏（设置工作目录 + 独立进程） |

## 📄 License

MIT
