<div align="center">
<img height=150 src="app-icon.png" />
</div>
<p align="center">
<span>English</span>
<span> | </span>
<a href="README_cn.md">中文</a>
</p>
<p align="center"><span>A desktop file search engine — enhanced fork of <a href="https://github.com/naaive/orange">naaive/orange</a>.</span></p>



<div align="center">

[![Download Counts](https://img.shields.io/github/downloads/wosens/orange/total?style=flat)](https://github.com/wosens/orange/releases)
[![Stars Count](https://img.shields.io/github/stars/wosens/orange?style=flat)](https://github.com/wosens/orange/stargazers) [![Forks Count](https://img.shields.io/github/forks/wosens/orange.svg?style=flat)](https://github.com/wosens/orange/network/members)
[![LICENSE](https://img.shields.io/badge/license-gpl-green?style=flat)](https://github.com/wosens/orange/blob/master/LICENSE)

[![Windows Support](https://img.shields.io/badge/Windows-0078D6?style=flat&logo=windows&logoColor=white)](https://github.com/wosens/orange/releases)
</div>

## What is Orange?

![Demo](screenshot/orange_v0.3.0.gif)

Orange is a **file search** desktop application built with Tauri + React + Rust ([Tantivy](https://github.com/quickwit-oss/tantivy)).

This repository is an enhanced fork of [naaive/orange](https://github.com/naaive/orange), focused on Windows desktop experience.

## ✨Features

Core (upstream):

- Fast search response
- Low memory and low cpu usage
- Easy to use, comes with tokenization (Chinese), pinyin and auto completion
- Monitor file changes in real time
- Lightweight installation package
- Simple and elegant UI

Enhancements in this fork:

- Multi-select in results list: Ctrl / Shift click and drag marquee selection
- Context menu **Open containing folder**: locates and highlights the file in Explorer (single or multi-select)
- Context menu **Copy path**: copies all selected paths via native Win32 clipboard — paste files directly in Explorer, or paths as text
- Sortable result columns (name / modified time / size / path), click table header to sort
- Search box auto-focus on startup / tray activation / second launch
- Built-in search syntax help dialog (English & Chinese with examples) and About dialog
- App version shown in the window title

## Build 
- Setup Tauri dev environment (https://tauri.studio/docs/getting-started/setting-up-macos)
- Run `yarn`
- Run `yarn build`
- Run `yarn tauri-build`


## Download

Go to [release page](https://github.com/wosens/orange/releases).


## Thanks
- Original project [naaive/orange](https://github.com/naaive/orange)
- Tauri https://tauri.studio
- Notify https://github.com/notify-rs/notify
- React https://github.com/facebook/react
- Tantivy https://github.com/quickwit-oss/tantivy
- Kv https://github.com/zshipko/rust-kv




## LICENSE

[GPL](https://github.com/wosens/orange/blob/master/LICENSE)
