import {invoke} from "@tauri-apps/api";
import i18next from "i18next";

const fileType2ext = {
    4: "bmp jpg gif png jpeg",
    3: "mp4 mov avi flv f4v mkv",
    2: "doc txt pdf ppt pptx docx xlsx xls",
}

export async function suggest(kw) {
    return await invoke('suggest', {
        kw: kw
    });
}

export async function search(kw, no) {
    let ext = fileType2ext[no];
    let dirOpt = undefined;
    if (no !== undefined) {
        if (no === '1') {
            dirOpt = true;
        }
    }
    return await invoke('search', {
        kw: kw,
        isDirOpt: dirOpt,
        extOpt: ext,
    });
}

export function open_file_location_in_terminal(row) {
    let _ = invoke('open_file_in_terminal', {
        kw: row.abs_path
    });
}

export function open_file_location(row, selectFile) {
    let _ = invoke('open_file_path', {
        kw: row.abs_path,
        selectFile: selectFile === true,
    });
}

// 复制路径到剪贴板：走 Rust 原生 Win32 剪贴板（WebView 的 navigator.clipboard/execCommand 链路
// 在 Tauri 下会静默失败且只能写纯文本），同时写入 CF_HDROP 与 CF_UNICODETEXT 两种格式：
// 资源管理器 Ctrl+V 直接粘贴出文件/文件夹本体，记事本等粘贴出路径文本。
// 失败侧由 copy_paths 命令记入 Rust 日志；这里仅向 console 报告便于开发期排查
export function copyPaths(paths) {
    invoke('copy_paths', {paths: paths}).catch((err) => {
        console.error("copy_paths invoke failed", err);
    });
}

export async function get_lang() {
    return await invoke('get_lang', {});
}

export function change_lang(lang) {
    let _ = invoke('change_lang', {
        lang: lang
    });

}

export async function walk_metrics() {
    return await invoke('walk_metrics', {});

}

export async function get_theme() {
    return await invoke('get_theme', {});
}

export function change_theme(theme) {
    let _ = invoke('change_theme', {
        theme: theme
    });
}

export async function add_exclude_path(path) {

    return await invoke('add_exclude_path', {
        path: path
    });
}

export async function remove_exclude_path(path) {
    return await invoke('remove_exclude_path', {
        path: path
    });
}

export function upgrade() {
    let _ = invoke('upgrade', {});
}

export function reindex() {
    let _ = invoke('reindex', {});
}

export async function get_exclude_paths() {
    return await invoke('get_exclude_paths', {});
}

export async function get_autostart() {
    return await invoke('get_autostart', {});
}

export function change_autostart(enabled) {
    let _ = invoke('change_autostart', {
        enabled: enabled
    });
}

export async function get_start_minimized() {
    return await invoke('get_start_minimized', {});
}

export function change_start_minimized(enabled) {
    let _ = invoke('change_start_minimized', {
        enabled: enabled
    });
}