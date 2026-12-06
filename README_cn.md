<div align="center">
<img height=150 src="app-icon.png" />
</div>
<p align="center">
<a href="README.md">English</a>
<span> | </span>
<span >中文</span>
</p>
<p align="center"><span>桌面文件搜索引擎 —— 基于 <a href="https://github.com/naaive/orange">naaive/orange</a> 的 Windows 增强版</span></p>



<div align="center">

[![Download Counts](https://img.shields.io/github/downloads/wosens/orange/total?style=flat)](https://github.com/wosens/orange/releases)
[![Stars Count](https://img.shields.io/github/stars/wosens/orange?style=flat)](https://github.com/wosens/orange/stargazers) [![Forks Count](https://img.shields.io/github/forks/wosens/orange.svg?style=flat)](https://github.com/wosens/orange/network/members)
[![LICENSE](https://img.shields.io/badge/license-gpl-green?style=flat)](https://github.com/wosens/orange/blob/master/LICENSE)

[![Windows Support](https://img.shields.io/badge/Windows-0078D6?style=flat&logo=windows&logoColor=white)](https://github.com/wosens/orange/releases)
</div>

## 介绍

![Demo](screenshot/orange_v0.3.0.gif)

Orange 是一款桌面**文件搜索**应用，基于 Tauri + React + Rust（[Tantivy](https://github.com/quickwit-oss/tantivy)）构建。

本仓库是 [naaive/orange](https://github.com/naaive/orange) 的二次开发增强版，聚焦 Windows 桌面使用体验。

## ✨特点

上游核心特性：

- 毫秒级搜索响应
- 低CPU、内存资源占用
- 使用简单，自带中文分词、拼音、补全
- 实时监听文件变化
- 轻量安装包
- 简单大方UI

本仓库增强特性：

- 搜索结果多选：Ctrl / Shift 点选、鼠标拖动框选
- 右键菜单**打开位置**：在资源管理器中定位并选中文件（支持多选）
- 右键菜单**复制路径**：复制全部选中项路径（走 Win32 原生剪贴板，资源管理器可直接粘贴出文件本体，也可粘贴路径文本）
- 结果列表表头点击排序（名称 / 修改时间 / 大小 / 路径）
- 启动 / 托盘唤起 / 二次启动时搜索框自动聚焦
- 内置搜索语法帮助对话框（中英双语带示例）与「关于」对话框
- 窗口标题栏显示版本号

## 编译 
- 搭建Tauri开发环境 (https://tauri.studio/docs/getting-started/setting-up-macos)
- 运行 `yarn`
- 运行 `yarn build`
- 运行 `yarn tauri-build`


## 下载

点击 [release page](https://github.com/wosens/orange/releases).


## 感谢
- 原项目 [naaive/orange](https://github.com/naaive/orange)
- Tauri https://tauri.studio
- Notify https://github.com/notify-rs/notify
- React https://github.com/facebook/react
- Tantivy https://github.com/quickwit-oss/tantivy
- Kv https://github.com/zshipko/rust-kv


## LICENSE

[GPL](https://github.com/wosens/orange/blob/master/LICENSE)
