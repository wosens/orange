import React, {useRef, useState} from 'react';
import {ContextualMenu, DetailsList, DetailsListLayoutMode, MarqueeSelection, mergeStyleSets, Selection, SelectionMode} from "@fluentui/react";
import * as R from "ramda";
import {FileIconType, getFileTypeIconProps, initializeFileTypeIcons} from '@fluentui/react-file-type-icons';
import {Icon} from "office-ui-fabric-react";
import moment from "moment";
import {copyPaths, open_file_location, open_file_location_in_terminal} from "./utils";
import {Marker} from "react-mark.js";
import {useTranslation} from "react-i18next";

// 从本地 public/item-types/ 加载文件类型图标（默认 CDN 在本机无法解析，会显示为方格）
initializeFileTypeIcons('item-types/');


function Items({kw,items, tokenized,setItems}) {

    const {t} = useTranslation();

    let [contextualMenuProps, setContextualMenuProps] = useState();

    // 多选状态：DetailsList 内置 ctrl/shift 多选，选中集合供右键菜单判断
    const selectionRef = useRef(new Selection());

    // 表头排序状态：sortField 为当前排序列字段，sortDesc 为是否降序；初始无排序（保持搜索结果顺序）
    let [sortField, setSortField] = useState('');
    let [sortDesc, setSortDesc] = useState(false);

    function bytesToSize(bytes) {
        const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB'];
        if (bytes === 0) return '0 Byte';
        const i = parseInt(Math.floor(Math.log(bytes) / Math.log(1024)));
        return Math.round(bytes / Math.pow(1024, i), 2) + ' ' + sizes[i];
    }

    function tsFmt(mod_at) {
        return moment.unix(mod_at).format("YYYY/MM/DD");
    }

    function _getKey(item, index) {
        return item.key;
    }

    function _onColumnClick(ev, col) {
        if (!col || !col.sortField) {
            return;
        }
        // 同列点击切换升降序，换列默认升序；数字列按数值比，文本列按 localeCompare
        const desc = (sortField === col.sortField) ? !sortDesc : false;
        setSortField(col.sortField);
        setSortDesc(desc);
        const sorted = [...items].sort((a, b) => {
            if (col.sortField === 'mod_at' || col.sortField === 'size') {
                return desc ? (b[col.sortField] - a[col.sortField]) : (a[col.sortField] - b[col.sortField]);
            }
            const av = (a[col.sortField] === undefined || a[col.sortField] === null) ? '' : a[col.sortField].toString();
            const bv = (b[col.sortField] === undefined || b[col.sortField] === null) ? '' : b[col.sortField].toString();
            return desc ? bv.localeCompare(av) : av.localeCompare(bv);
        });
        setItems(sorted);
    }

    function _onItemContextMenu(item, index, ev) {
        // 必须阻止默认行为：否则 WebView2 会弹出原生右键菜单，悬浮在本应用菜单之上，
        // 拦截对「打开位置/复制路径/Terminal打开」的点击（右键菜单点击无反应的根因）
        ev.preventDefault();
        const p = {
            target: ev,
            items: [
                {
                    key: t("rmenu-open"),
                    name: t("rmenu-open"),
                    onClick: () => {
                        // 多选时打开鼠标所指文件的位置；单个目标打开时定位并选中该文件
                        const selected = selectionRef.current.getSelection();
                        open_file_location(item, !(selected && selected.length > 1));
                    }
                },
                {
                    key: t("rmenu-copy-path"),
                    name: t("rmenu-copy-path"),
                    onClick: () => {
                        // 多选时按列表顺序复制所有选中项路径；单个目标仍复制该项。
                        // 注意：Fluent Selection 没有 isSelected(item) 方法（调用即 TypeError 且被
                        // try/catch 吞掉、剪贴板永远为空），多选集合用 getSelection()——它按列表顺序返回
                        try {
                            const sel = selectionRef.current.getSelection();
                            const paths = sel.length > 1 ? R.map(x => x.abs_path)(sel) : [item.abs_path];
                            copyPaths(paths);
                        } catch (err) {
                            console.error("copy path failed", err);
                        }
                    }
                },

                {
                    key: t("rmenu-open-in-terminal"),
                    name: t("rmenu-open-in-terminal"),
                    onClick: () => {
                        open_file_location_in_terminal(item)
                    }
                },
            ],
            onDismiss: () => {
                setContextualMenuProps(undefined)
            }
        };

        if (index > -1) {
            setContextualMenuProps(p)
        }

        return false;
    }

    const classNames = mergeStyleSets({
        fileIconHeaderIcon: {
            padding: 0,
            fontSize: "12px"
        },
        fileIconCell: {
            textAlign: "center",
            selectors: {
                "&:before": {
                    content: ".",
                    display: "inline-block",
                    verticalAlign: "middle",
                    height: "100%",
                    width: "0px",
                    visibility: "hidden"
                }
            }
        },
        fileIconImg: {
            verticalAlign: "middle",
            maxHeight: "16px",
            maxWidth: "16px"
        },
        controlWrapper: {
            display: "flex",
            flexWrap: "wrap"
        },
        exampleToggle: {
            display: "inline-block",
            marginBottom: "10px",
            marginRight: "30px"
        },
        selectionDetails: {
            marginBottom: "20px"
        }
    });

    const columns = [
        {
            key: "column1",
            name: "File Type",
            className: classNames.fileIconCell,
            iconClassName: classNames.fileIconHeaderIcon,
            ariaLabel:
                "Column operations for File type, Press to sort on File type",
            iconName: "Page",
            isIconOnly: true,
            fieldName: "name",
            minWidth: 16,
            maxWidth: 16,

            onRender: (item) => {
                let isDir = R.prop('is_dir')(item);
                let name = R.prop("name")(item);
                const extSplit = R.split('.');
                let ext = R.last(extSplit(name));
                // let ext = "exe";
                // item.name
                return (
                    <div>
                        {
                            isDir ? <Icon {...getFileTypeIconProps({
                                    type: FileIconType.folder,
                                    size: 20,
                                    imageFileType: 'svg'
                                })} /> :
                                <Icon {...getFileTypeIconProps({extension: ext, size: 20, imageFileType: 'png'})} />
                        }
                    </div>
                );
            }
        },
        {
            key: "column2",
            name: t("name"),
            minWidth: 50,
            maxWidth: 200,
            isRowHeader: true,
            isResizable: true,
            data: "string",
            isPadded: true,
            sortField: "name",
            onColumnClick: _onColumnClick,
            isSorted: sortField === "name",
            isSortedDescending: sortDesc,
            onRender: (item) => {
                return <span>
                <Marker mark={tokenized} options={{ className: "marker" }}>
       {item.name}
      </Marker>
                </span>;
            },
        },
        {
            key: "column3",
            name: t("last-modified"),
            fieldName: "mod_at",
            minWidth: 70,
            maxWidth: 90,
            isResizable: true,
            data: "number",
            sortField: "mod_at",
            onColumnClick: _onColumnClick,
            isSorted: sortField === "mod_at",
            isSortedDescending: sortDesc,
            onRender: (item) => {
                return <span>{tsFmt(item.mod_at)}</span>;
            },
            isPadded: true
        },
        {
            key: "column4",
            name: t("size"),
            fieldName: "size",
            minWidth: 40,
            maxWidth: 60,
            isResizable: true,
            isCollapsible: true,
            data: "string",
            sortField: "size",
            onColumnClick: _onColumnClick,
            isSorted: sortField === "size",
            isSortedDescending: sortDesc,
            onRender: (item) => {
                return <span>{item.is_dir?"-":bytesToSize(item.size)}</span>;
            },
            isPadded: true
        },
        {
            key: "column5",
            name: t("path"),
            fieldName: "abs_path",
            minWidth: 70,
            isResizable: true,
            isCollapsible: true,
            data: "number",
            sortField: "abs_path",
            onColumnClick: _onColumnClick,
            isSorted: sortField === "abs_path",
            isSortedDescending: sortDesc,
            onRender: (item) => {
                return <span>{item.abs_path}</span>;
            }
        }
    ];


    return (
        <div>
            <MarqueeSelection selection={selectionRef.current}>
                <DetailsList
                    onItemContextMenu={_onItemContextMenu}
                    items={items}
                    compact={true}
                    columns={columns}
                    selection={selectionRef.current}
                    selectionMode={SelectionMode.multiple}
                    getKey={_getKey}
                    setKey="none"
                    layoutMode={DetailsListLayoutMode.justified}
                    isHeaderVisible={true}
                />
            </MarqueeSelection>

            <ContextualMenu {...contextualMenuProps} />
        </div>
    );
}


export default Items;