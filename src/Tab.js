import React, {useEffect, useState} from 'react';
import {app} from "@tauri-apps/api";

import {
    ContextualMenu,
    DefaultButton,
    Dialog,
    DialogFooter,
    DialogType,
    Dropdown,
    IconButton,
    Label,
    MessageBar,
    MessageBarType,
    Panel,
    Pivot,
    PivotItem,
    PrimaryButton,
    TextField,
    Toggle
} from "@fluentui/react";
import {
    add_exclude_path,
    change_autostart,
    change_lang,
    change_start_minimized,
    change_theme,
    get_autostart,
    get_exclude_paths,
    get_start_minimized,
    reindex,
    remove_exclude_path,
    search, upgrade
} from "./utils";
import {useBoolean, useId} from "@fluentui/react-hooks";
import appIcon from "./icon.png";
import {useTranslation} from "react-i18next";
import i18next from "i18next";

const dialogStyles = {main: {maxWidth: 450}};
const aboutDialogStyles = {main: {maxWidth: 450, minWidth: 380}};
const helpDialogStyles = {main: {maxWidth: 520, minWidth: 420}};
const dragOptions = {
    moveMenuItemText: 'Move',
    closeMenuItemText: 'Close',
    menu: ContextualMenu,
    keepInBounds: true,
};


const Tab = ({setSelectedKey, selectedKey, kw, setItems,setTheme,theme,lang,setLang,setTokenized}) => {

    const [isOpen, {setTrue: openPanel, setFalse: dismissPanel}] = useBoolean(false);
    const {t} = useTranslation();
    let [excludePath, setExcludePath] = useState();
    let [show, setShow] = useState(false);
    let [toastText, setToastText] = useState('');
    let [version, setVersion] = useState('');
    let [excludePaths, setExcludePaths] = useState([]);
    let [autostart, setAutostart] = useState(false);
    let [startMinimized, setStartMinimized] = useState(false);

    const [hideDialog, {toggle: toggleHideDialog}] = useBoolean(true);
    const [hideAboutDialog, {toggle: toggleAboutDialog}] = useBoolean(true);
    const [hideHelpDialog, {toggle: toggleHelpDialog}] = useBoolean(true);
    const [isDraggable, {toggle: toggleIsDraggable}] = useBoolean(false);
    const labelId = useId('dialogLabel');
    const subTextId = useId('subTextLabel');

    const dialogContentProps = {
        type: DialogType.normal,
        title: t('reindex'),
        closeButtonAriaLabel: 'Close',
        subText: t("reindex-dialog"),
    };

    function toast(txt) {
        setToastText(txt);
        setShow(true);
        setTimeout(() => setShow(false), 2000);
    }

    useEffect(async () => {
        setExcludePaths(await get_exclude_paths());
        setAutostart(await get_autostart());
        setStartMinimized(await get_start_minimized());
        let version = await app.getVersion();
        setVersion(version);
    }, [])
    const options = [
        {key: 'en', text: 'EN'},
        {key: 'zh-CN', text: '中文'},
    ];

    const themes = [
        {key: 0, text: t("theme-default")},
        {key: 1, text: t("theme-light-purple")},
        {key: 2, text: t("theme-light-blue")},
    ];

    const dropdownStyles = {
        dropdown: {width: 300},
    };

    async function handleAddExcludePath() {
        if (await add_exclude_path(excludePath) === 1) {
            toast(t("add_exclude_path_err"));

        } else {
            setExcludePath("");
            setExcludePaths(await get_exclude_paths());
        }
    }

    async function handleRemoveExcludePath(path) {
        await remove_exclude_path(path)
        setExcludePaths(await get_exclude_paths());
    }

    function handle_reindex() {
        toggleHideDialog();
        reindex();
    }

    function handle_theme_change(_, item) {
        let key = item.key;
        setTheme(key);
        change_theme(key);
    }

    function handle_upgrade() {
       upgrade()
    }
    function handle_lang_change(_, item) {
        let key = item.key;
        setLang(key);
        change_lang(key);
        i18next.changeLanguage(key, (err, t) => {
            if (err) return console.log('something went wrong loading', err);
            t('key'); // -> same as i18next.t
        });
    }

    function handle_autostart_change(_, checked) {
        setAutostart(checked);
        change_autostart(checked);
    }

    function handle_start_minimized_change(_, checked) {
        setStartMinimized(checked);
        change_start_minimized(checked);
    }

    const modalProps = React.useMemo(
        () => ({
            titleAriaId: labelId,
            subtitleAriaId: subTextId,
            isBlocking: false,
            styles: dialogStyles,
            dragOptions: isDraggable ? dragOptions : undefined,
        }),
        [isDraggable, labelId, subTextId],
    );

    return (
        <div className={"tabs"}>

            <Dialog
                hidden={hideDialog}
                onDismiss={toggleHideDialog}
                dialogContentProps={dialogContentProps}
                modalProps={modalProps}
            >
                <DialogFooter>
                    <PrimaryButton onClick={handle_reindex} text={t("confirm")}/>
                    <DefaultButton onClick={toggleHideDialog} text={t("cancel")}/>
                </DialogFooter>
            </Dialog>
            <Dialog
                hidden={hideAboutDialog}
                onDismiss={toggleAboutDialog}
                dialogContentProps={{
                    type: DialogType.normal,
                    title: t("about"),
                    closeButtonAriaLabel: 'Close',
                }}
                modalProps={{isBlocking: false, styles: aboutDialogStyles}}
            >
                <div className="about-body">
                    <div className="about-head">
                        <img className="about-logo" src={appIcon} alt="Orange"/>
                        <div className="about-title">
                            <div className="about-name">Orange</div>
                            <div className="about-sub">{t("version") + version}</div>
                        </div>
                    </div>
                    <div className="about-desc">{t("about-desc")}</div>
                    <div className="about-divider"/>
                    <div className="about-line">{t("about-author")}</div>
                    <div className="about-line">{t("about-date")}</div>
                    <div className="about-line about-origin">{t("about-origin")}</div>
                </div>
                <DialogFooter>
                    <PrimaryButton onClick={toggleAboutDialog} text={t("confirm")}/>
                </DialogFooter>
            </Dialog>
            <Dialog
                hidden={hideHelpDialog}
                onDismiss={toggleHelpDialog}
                dialogContentProps={{
                    type: DialogType.normal,
                    title: t("help-title"),
                    closeButtonAriaLabel: 'Close',
                }}
                modalProps={{isBlocking: false, styles: helpDialogStyles}}
            >
                <div className="help-body">
                    <div className="help-section">
                        <div className="help-section-title">{t("help-kw-title")}</div>
                        <div className="help-section-desc">{t("help-kw-desc")}</div>
                        <div className="help-example">
                            <span className="help-example-cmd">{t("help-kw-ex")}</span>
                            <span className="help-example-note">{t("help-kw-to")}</span>
                        </div>
                    </div>
                    <div className="help-section">
                        <div className="help-section-title">{t("help-sym-title")}</div>
                        <div className="help-section-desc">{t("help-sym-desc")}</div>
                        <div className="help-example">
                            <span className="help-example-cmd">{t("help-sym-ex")}</span>
                            <span className="help-example-note">{t("help-sym-to")}</span>
                        </div>
                    </div>
                    <div className="help-section">
                        <div className="help-section-title">{t("help-case-title")}</div>
                        <div className="help-section-desc">{t("help-case-desc")}</div>
                        <div className="help-example">
                            <span className="help-example-cmd">{t("help-case-ex")}</span>
                            <span className="help-example-note">{t("help-case-to")}</span>
                        </div>
                    </div>
                    <div className="help-section">
                        <div className="help-section-title">{t("help-zh-title")}</div>
                        <div className="help-section-desc">{t("help-zh-desc")}</div>
                        <div className="help-example">
                            <span className="help-example-cmd">{t("help-zh-ex")}</span>
                            <span className="help-example-note">{t("help-zh-to")}</span>
                        </div>
                    </div>
                    <div className="help-section">
                        <div className="help-section-title">{t("help-py-title")}</div>
                        <div className="help-section-desc">{t("help-py-desc")}</div>
                        <div className="help-example">
                            <span className="help-example-cmd">{t("help-py-ex")}</span>
                            <span className="help-example-note">{t("help-py-to")}</span>
                        </div>
                    </div>
                    <div className="help-section">
                        <div className="help-section-title">{t("help-wild-title")}</div>
                        <div className="help-section-desc">{t("help-wild-desc")}</div>
                        <div className="help-example">
                            <span className="help-example-cmd">{t("help-wild-ex")}</span>
                            <span className="help-example-note">{t("help-wild-to")}</span>
                        </div>
                    </div>
                </div>
                <DialogFooter>
                    <PrimaryButton onClick={toggleHelpDialog} text={t("confirm")}/>
                </DialogFooter>
            </Dialog>
            <Panel
                isLightDismiss
                headerText={t("setting-header")}
                isOpen={isOpen}
                onDismiss={dismissPanel}
                // You MUST provide this prop! Otherwise screen readers will just say "button" with no label.
                closeButtonAriaLabel="Close"
            >
                {
                    show ? <MessageBar messageBarType={MessageBarType.error}>
                        {toastText}
                    </MessageBar> : ""
                }
                <div className="setting-item" >
                    <Dropdown
                        onChange={handle_lang_change}
                        label={t("lang")}
                        selectedKey={lang}
                        options={options}
                        styles={dropdownStyles}
                    />
                </div>
                <div className="setting-item">
                    <Dropdown
                        onChange={handle_theme_change}
                        label={t("theme")}
                        selectedKey={theme}
                        options={themes}
                        styles={dropdownStyles}
                    />
                </div>
                <div className="setting-item">
                    <Label>{t("startup")}</Label>
                    <Toggle label={t("autostart")} checked={autostart}
                            onChange={handle_autostart_change}/>
                    <Toggle label={t("start-minimized")} checked={startMinimized}
                            onChange={handle_start_minimized_change}/>
                </div>
                <div className="setting-item">
                    <Label>{t("version")+version}</Label>
                    <DefaultButton text={t("upgrade")} onClick={handle_upgrade}/>
                </div>
                <div className="setting-item">
                    <Label>{t("about")}</Label>
                    <DefaultButton text={t("about")} onClick={toggleAboutDialog}/>
                </div>
                <div className="setting-item">
                    <Label>{t("help")}</Label>
                    <DefaultButton text={t("help")} onClick={toggleHelpDialog}/>
                </div>
                <div className="setting-item">

                    <TextField label={t("exclude-path-label")} value={excludePath} placeholder={t("path")}
                               onChange={(e) => setExcludePath(e.target.value)}/>
                    <div className="added">
                        {
                            excludePaths.map(x => <div className="added-item" key={x}>
                                <Label>{x}</Label>
                                <IconButton iconProps={{iconName: 'RemoveFilter'}} title={t("remove")}
                                            onClick={() => handleRemoveExcludePath(x)}/>
                            </div>)
                        }

                    </div>
                    <div className="add">
                        <DefaultButton text={t("add")} onClick={handleAddExcludePath}/>
                        <DefaultButton text={t("reindex")} onClick={toggleHideDialog}/>
                    </div>

                </div>

            </Panel>

            <Pivot aria-label="Count and Icon Pivot Example" selectedKey={String(selectedKey)} onLinkClick={(event) => {
                let key = event.key.substr(1);
                setSelectedKey(key)
                search(kw, key).then(({file_view,tokenized}) => {
                    setItems(file_view);
                    setTokenized(tokenized);

                })
            }}>
                {/*https://uifabricicons.azurewebsites.net/?help*/}
                <PivotItem headerText={t("all")} itemIcon="ViewAll2" itemKey="0">
                </PivotItem>
                <PivotItem headerText={t("folder")} itemIcon="FabricFolder" itemKey="1">
                </PivotItem>
                <PivotItem headerText={t("document")} itemIcon="Document" itemKey="2">
                </PivotItem>
                <PivotItem headerText={t("video")} itemIcon="Video" itemKey="3">
                </PivotItem>
                <PivotItem headerText={t("photo")} itemIcon="Photo2" itemKey="4">
                </PivotItem>
            </Pivot>
            <div className={"menu"} onClick={openPanel}>
                <IconButton iconProps={{iconName: 'CollapseMenu'}} title={t("setting-header")}/>
            </div>
        </div>
    );
};

export default Tab;