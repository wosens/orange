import * as React from 'react';
import * as ReactDOM from 'react-dom';
import './index.css'
import App from "./App";
import {createTheme, initializeIcons, mergeStyles, ThemeProvider} from '@fluentui/react';
import i18n from "i18next";
import {initReactI18next} from "react-i18next";
import {change_lang, get_lang} from "./utils";
import i18next from "i18next";
import Theme from "./Theme";


// 从本地 public/icons/ 加载 Fabric MDL2 字体（默认 CDN 在本机无法解析，会显示为方格）
initializeIcons('icons/')
// Inject some global styles
mergeStyles({
    ':global(body,html,#root)': {
        margin: 0,
        padding: 0,
        height: '100vh',
    },
});
let _ = i18n
    .use(initReactI18next)
    .init({
        resources: {
            "en": {
                translation: {
                    "setting-header": "Setting",
                    "exclude-path-label":"Exclude Path",
                    "add":"Add",
                    "all":"All",
                    "photo":"Photo",
                    "video":"Video",
                    "document":"Document",
                    "folder":"Folder",
                    "name":"Name",
                    "last-modified":"Last Modified",
                    "size":"Size",
                    "path":"Path",
                    "lang":"Language",
                    "theme":"Theme",
                    "theme-default":"Default",
                    "theme-light-purple":"Light Purple",
                    "theme-light-blue":"Light Blue",
                    "startup":"Startup",
                    "autostart":"Launch at system startup",
                    "start-minimized":"Minimize to tray after startup",
                    "reindex":"Reindex",
                    "reindex-dialog":"Do you want to Reindex? It will take effect on next reboot!",
                    "remove":"Remove",
                    "confirm":"Confirm",
                    "cancel":"Cancel",
                    "add_exclude_path_err":"Invalid path",
                    "upgrade":"Upgrade",
                    "version":"Version V",
                    "about":"About",
                    "about-desc":"A cross-platform file search engine",
                    "about-author":"Author: 梅文海",
                    "about-date":"Date: 2026.11",
                    "about-origin":"Original Author: naaive (Orange, https://github.com/naaive/orange)",
                    "help":"Help",
                    "help-title":"Search Help",
                    "help-kw-title":"Multiple Keywords",
                    "help-kw-desc":"Separate keywords with spaces. A file is returned when any keyword matches (OR).",
                    "help-kw-ex":"report 2024",
                    "help-kw-to":"finds files containing “report” or “2024”",
                    "help-sym-title":"Symbols Act as Separators",
                    "help-sym-desc":"- + , . : / \\ _ are all treated as spaces, so you can type a file name part by part.",
                    "help-sym-ex":"my-file.txt",
                    "help-sym-to":"works like: my file txt",
                    "help-case-title":"Case Insensitive",
                    "help-case-desc":"English upper and lower case letters are equivalent.",
                    "help-case-ex":"README",
                    "help-case-to":"finds the same files as readme",
                    "help-zh-title":"Chinese Search",
                    "help-zh-desc":"Traditional Chinese is converted to Simplified automatically, and sentences are segmented automatically, so you can search with a whole phrase.",
                    "help-zh-ex":"項目報告",
                    "help-zh-to":"finds files named 项目报告",
                    "help-py-title":"Pinyin Search",
                    "help-py-desc":"Chinese words in file names are also indexed by their full pinyin and initials, so you can find them by typing pinyin.",
                    "help-py-ex":"gongsi or gs",
                    "help-py-to":"finds files whose name contains the word 公司",
                    "help-wild-title":"About Wildcards",
                    "help-wild-desc":"* and ? have no wildcard meaning here. A trailing * or ? is simply ignored, so report* and report? just search the whole word report. But a * at the beginning — like *report or *.pdf — or a single * alone matches ALL files, not only the ones you expect.",
                    "help-wild-ex":"*.pdf",
                    "help-wild-to":"lists ALL files (the . counts as a space, leaving a lone match-all *), not just pdf files",
                    "rmenu-open":"Open Location",
                    "rmenu-copy-path":"Copy Path",
                    "rmenu-open-in-terminal":"Open in Terminal",
                    "progress":"Progress: ",
                    "file-indexed":"File indexed: ",
                }
            },
            "zh-CN":{
                translation: {
                    "setting-header": "设置",
                    "exclude-path-label":"排除路径",
                    "add":"添加",
                    "all":"所有",
                    "photo":"图片",
                    "video":"视频",
                    "document":"文档",
                    "folder":"文件夹",
                    "name":"名称",
                    "last-modified":"上次修改",
                    "size":"大小",
                    "path":"路径",
                    "lang":"语言",
                    "theme":"主题",
                    "theme-default":"默认",
                    "theme-light-purple":"浅紫色",
                    "theme-light-blue":"浅蓝色",
                    "startup":"启动",
                    "autostart":"随系统启动",
                    "start-minimized":"开机启动后最小化到托盘区",
                    "reindex":"重索引",
                    "reindex-dialog":"您确认要重新索引吗？它将在下一次重启时生效！",
                    "remove":"删除",
                    "confirm":"确认",
                    "cancel":"取消",
                    "add_exclude_path_err":"非法路径",
                    "upgrade":"升级",
                    "version":"版本 V",
                    "about":"关于",
                    "about-desc":"跨平台文件搜索引擎",
                    "about-author":"作者：梅文海",
                    "about-date":"日期：2026.11",
                    "about-origin":"原作者：naaive（Orange，https://github.com/naaive/orange）",
                    "help":"帮助",
                    "help-title":"搜索帮助",
                    "help-kw-title":"多关键词",
                    "help-kw-desc":"关键词用空格分隔，任意一个命中即返回该文件（或关系）。",
                    "help-kw-ex":"报告 2024",
                    "help-kw-to":"找出含“报告”或含“2024”的文件",
                    "help-sym-title":"符号即分隔符",
                    "help-sym-desc":"- + , . : / \\ _ 一律视作空格，文件名可以拆开来输。",
                    "help-sym-ex":"my-file.txt",
                    "help-sym-to":"等价于：my file txt",
                    "help-case-title":"大小写不敏感",
                    "help-case-desc":"英文大小写完全等价。",
                    "help-case-ex":"README",
                    "help-case-to":"与输入 readme 结果相同",
                    "help-zh-title":"中文搜索",
                    "help-zh-desc":"繁体自动转简体，整句自动分词，可以直接输入短语搜索。",
                    "help-zh-ex":"項目報告",
                    "help-zh-to":"找到名为 项目报告 的文件",
                    "help-py-title":"拼音搜索",
                    "help-py-desc":"文件名里的中文词同时按全拼与首字母建了索引，可以直接用拼音输入搜索。",
                    "help-py-ex":"gongsi 或 gs",
                    "help-py-to":"找出名称里含「公司」一词的文件",
                    "help-wild-title":"关于通配符",
                    "help-wild-desc":"* 和 ? 在这里没有通配符含义：跟在词尾会被直接忽略，report*、report? 实际就按整词 report 匹配；但开头的 *（如 *report、*.pdf）以及单独一个 * 会匹配全部文件，而不是你想要的那些。",
                    "help-wild-ex":"*.pdf",
                    "help-wild-to":"会列出全部文件（. 视作空格后剩下孤立的匹配全部的 *），并不是只列 pdf",
                    "rmenu-open":"打开位置",
                    "rmenu-copy-path":"复制路径",
                    "rmenu-open-in-terminal":"Terminal打开",
                    "progress":"进度: ",
                    "file-indexed":"已索引文件: ",
                }
            }
        },
        lng: "en",
        fallbackLng: "en",
        interpolation: {
            escapeValue: false
        }
    });






ReactDOM.render(<>
    <Theme/>
</>, document.getElementById('root'));



