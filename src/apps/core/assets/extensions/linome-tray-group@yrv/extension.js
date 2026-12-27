// SPDX-License-Identifier: MIT OR GPL-2.0-or-later

import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import St from 'gi://St';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

const STATUS_AREA_ID = 'linome-tray-group';
const INDICATOR_PREFIX = 'appindicator-';
const DEFAULT_DRAWER_PADDING = 8;
const MAX_DRAWER_PADDING = 24;
const DEFAULT_ICON_PADDING = 8;
const MAX_ICON_PADDING = 24;
const DEFAULT_DRAWER_COLUMNS = 3;
const MIN_DRAWER_COLUMNS = 1;
const MAX_DRAWER_COLUMNS = 10;
const MIN_DRAWER_OPACITY = 0.88;

export default class LinomeTrayGroupExtension extends Extension {
    enable() {
        this._config = {
            mode: 'popup',
            pinned: [],
            drawer_padding: DEFAULT_DRAWER_PADDING,
            icon_padding: DEFAULT_ICON_PADDING,
            drawer_columns: DEFAULT_DRAWER_COLUMNS,
        };
        this._expanded = false;
        this._syncing = false;
        this._managed = new Map();
        this._reloadTimeoutId = null;
        this._pollTimeoutId = null;
        this._closeDrawerIdleId = null;
        this._rightBoxSignalId = null;
        this._watchedRightBox = null;
        this._menuOpenSignalId = null;
        this._buttonPressSignalId = null;
        this._monitor = null;
        this._monitorSignalId = null;
        this._themeContext = null;
        this._themeChangedSignalId = null;
        this._interfaceSettings = null;
        this._colorSchemeSignalId = null;

        this._configPath = GLib.build_filenamev([
            GLib.get_user_config_dir(),
            'linome',
            'tray-group.json',
        ]);

        this._loadConfig();
        this._setupButton();
        this._setupThemeMonitor();
        this._drawerMenuManager = new PopupMenu.PopupMenuManager(this._button);
        // GNOME Shell 50 switches/closes menus on ENTER via _changeMenu().
        this._drawerMenuManager._changeMenu = () => {};
        if (this._button?.menu) {
            Main.panel.menuManager.removeMenu(this._button.menu);
            this._drawerMenuManager.addMenu(this._button.menu);
        }
        // Keep indicator menus in a separate manager so opening an app menu does
        // not hide the tray drawer (which would trigger PanelMenu.Button.vfunc_hide).
        this._indicatorMenuManager = new PopupMenu.PopupMenuManager(this._button);
        this._indicatorMenuManager._changeMenu = () => {};
        this._setupConfigMonitor();
        this._watchRightBox();
        this._syncIndicators();

        this._pollTimeoutId = GLib.timeout_add_seconds(
            GLib.PRIORITY_DEFAULT,
            2,
            () => {
                this._watchRightBox();
                this._syncIndicators();
                return GLib.SOURCE_CONTINUE;
            }
        );
    }

    disable() {
        if (this._reloadTimeoutId !== null) {
            GLib.source_remove(this._reloadTimeoutId);
            this._reloadTimeoutId = null;
        }
        if (this._closeDrawerIdleId !== null) {
            GLib.source_remove(this._closeDrawerIdleId);
            this._closeDrawerIdleId = null;
        }
        if (this._pollTimeoutId !== null) {
            GLib.source_remove(this._pollTimeoutId);
            this._pollTimeoutId = null;
        }
        if (this._monitor) {
            if (this._monitorSignalId !== null) {
                this._monitor.disconnect(this._monitorSignalId);
                this._monitorSignalId = null;
            }
            this._monitor.cancel();
            this._monitor = null;
        }
        if (this._themeContext && this._themeChangedSignalId !== null) {
            try {
                this._themeContext.disconnect(this._themeChangedSignalId);
            } catch {
                // Theme context may already be disposed.
            }
            this._themeChangedSignalId = null;
        }
        this._themeContext = null;

        if (this._interfaceSettings && this._colorSchemeSignalId !== null) {
            try {
                this._interfaceSettings.disconnect(this._colorSchemeSignalId);
            } catch {
                // Settings object may already be disposed.
            }
            this._colorSchemeSignalId = null;
        }
        this._interfaceSettings = null;

        if (this._watchedRightBox && this._rightBoxSignalId !== null) {
            try {
                this._watchedRightBox.disconnect(this._rightBoxSignalId);
            } catch {
                // Box may already be destroyed during shell shutdown/reload.
            }
            this._rightBoxSignalId = null;
            this._watchedRightBox = null;
        }

        this._restoreAllIndicators();

        if (this._button) {
            if (this._button.menu)
                this._drawerMenuManager?.removeMenu(this._button.menu);
            if (this._menuOpenSignalId !== null) {
                this._button.menu.disconnect(this._menuOpenSignalId);
                this._menuOpenSignalId = null;
            }
            if (this._buttonPressSignalId !== null) {
                this._button.disconnect(this._buttonPressSignalId);
                this._buttonPressSignalId = null;
            }
            this._button.destroy();
            this._button = null;
            this._icon = null;
            this._drawerBox = null;
            this._drawerLayout = null;
        }
        this._drawerMenuManager = null;
        this._indicatorMenuManager = null;
        this._syncing = false;
    }

    _setupButton() {
        this._button = new PanelMenu.Button(0.5, 'Linome Tray Group', false);
        this._button.add_style_class_name('linome-tray-group-button');
        this._button.menu.actor.add_style_class_name('linome-tray-drawer-menu');

        this._icon = new St.Icon({
            icon_name: 'pan-up-symbolic',
            style_class: 'system-status-icon',
        });
        this._button.add_child(this._icon);

        const drawerItem = new PopupMenu.PopupBaseMenuItem({
            reactive: false,
            can_focus: false,
            style_class: 'linome-tray-drawer-item',
        });
        this._drawerLayout = new Clutter.GridLayout({
            column_spacing: 4,
            row_spacing: 4,
            column_homogeneous: true,
            row_homogeneous: true,
        });
        this._drawerBox = new St.Widget({
            style_class: 'linome-tray-drawer-box',
            layout_manager: this._drawerLayout,
        });
        drawerItem.add_child(this._drawerBox);
        this._button.menu.addMenuItem(drawerItem);

        this._buttonPressSignalId = this._button.connect('button-press-event', () => {
            if (this._config.mode === 'inline') {
                this._button.menu.close(false);
                this._expanded = !this._expanded;
                this._updateIcon();
                this._syncIndicators();
                return Clutter.EVENT_STOP;
            }
            return Clutter.EVENT_PROPAGATE;
        });

        this._menuOpenSignalId = this._button.menu.connect('open-state-changed', (_menu, isOpen) => {
            if (isOpen)
                this._syncDrawerTone();
            if (this._config.mode === 'popup') {
                this._updateIcon(isOpen);
            }
        });

        Main.panel.addToStatusArea(STATUS_AREA_ID, this._button, 1, 'right');
        this._applyDrawerPadding();
        this._updateIcon(false);
    }

    _setupThemeMonitor() {
        try {
            this._themeContext = St.ThemeContext.get_for_stage(global.stage);
            this._themeChangedSignalId = this._themeContext.connect('changed', () => {
                this._syncDrawerTone();
            });
        } catch (e) {
            log(`linome-tray-group: unable to watch shell theme context: ${e}`);
        }

        try {
            this._interfaceSettings = new Gio.Settings({
                schema_id: 'org.gnome.desktop.interface',
            });
            this._colorSchemeSignalId = this._interfaceSettings.connect(
                'changed::color-scheme',
                () => this._syncDrawerTone()
            );
        } catch (e) {
            log(`linome-tray-group: unable to watch color-scheme: ${e}`);
        }

        this._syncDrawerTone();
    }

    _colorLuminance(color) {
        return 0.2126 * color.red + 0.7152 * color.green + 0.0722 * color.blue;
    }

    _resolvePanelSurface() {
        const visited = new Set();
        let actor = this._button?.get_parent?.() ?? null;
        while (actor && actor !== global.stage) {
            visited.add(actor);
            try {
                const node = actor.peek_theme_node?.() ?? null;
                if (node) {
                    const bg = node.get_background_color();
                    if (bg && bg.alpha > 20) {
                        const isLight = this._colorLuminance(bg) >= 128;
                        const alpha = Math.max(MIN_DRAWER_OPACITY, Math.min(1.0, bg.alpha / 255));
                        return { r: bg.red, g: bg.green, b: bg.blue, alpha, isLight };
                    }
                }
            } catch {
                // Theme node may not be ready yet.
            }
            actor = actor.get_parent?.() ?? null;
        }

        if (Main.panel && !visited.has(Main.panel)) {
            try {
                const node = Main.panel.peek_theme_node?.() ?? null;
                if (node) {
                    const bg = node.get_background_color();
                    if (bg && bg.alpha > 20) {
                        const isLight = this._colorLuminance(bg) >= 128;
                        const alpha = Math.max(MIN_DRAWER_OPACITY, Math.min(1.0, bg.alpha / 255));
                        return { r: bg.red, g: bg.green, b: bg.blue, alpha, isLight };
                    }
                }
            } catch {
                // Theme node may not be ready yet.
            }
        }

        let isLight = null;
        for (const target of [this._icon, this._button]) {
            try {
                const node = target?.peek_theme_node?.() ?? null;
                if (node) {
                    const fg = node.get_foreground_color();
                    if (fg && fg.alpha > 20) {
                        isLight = this._colorLuminance(fg) < 128;
                        break;
                    }
                }
            } catch {
                // Foreground color lookup failed.
            }
        }

        if (isLight === null) {
            try {
                isLight = this._interfaceSettings?.get_string('color-scheme') === 'prefer-light';
            } catch {
                isLight = false;
            }
        }

        return isLight
            ? { r: 246, g: 245, b: 244, alpha: 0.94, isLight: true }
            : { r: 30, g: 30, b: 34, alpha: 0.94, isLight: false };
    }

    _syncDrawerTone() {
        if (!this._drawerBox)
            return;

        const surface = this._resolvePanelSurface();
        const bgCss = `rgba(${surface.r}, ${surface.g}, ${surface.b}, ${surface.alpha.toFixed(2)})`;
        const borderCss = surface.isLight
            ? 'rgba(0, 0, 0, 0.12)'
            : 'rgba(255, 255, 255, 0.14)';
        const fgCss = surface.isLight ? '#222222' : '#f2f2f2';

        if (this._button?.menu?.box) {
            this._button.menu.box.set_style(
                `background-color: ${bgCss}; border-color: ${borderCss}; color: ${fgCss};`
            );
        }

        if (this._button?.menu?.actor) {
            try {
                const actorNode = this._button.menu.actor.peek_theme_node?.() ?? null;
                const [hasArrowBg, arrowBg] = actorNode
                    ? actorNode.lookup_color('-arrow-background-color', false)
                    : [false, null];
                if (hasArrowBg && arrowBg && arrowBg.alpha > 20) {
                    this._button.menu.actor.set_style(
                        `-arrow-background-color: ${bgCss}; -arrow-border-color: ${borderCss};`
                    );
                } else {
                    this._button.menu.actor.set_style(null);
                }
            } catch {
                // Theme node may not be ready yet.
            }
        }

        if (surface.isLight) {
            this._drawerBox.remove_style_class_name('linome-tray-dark');
            this._drawerBox.add_style_class_name('linome-tray-light');
        } else {
            this._drawerBox.remove_style_class_name('linome-tray-light');
            this._drawerBox.add_style_class_name('linome-tray-dark');
        }
    }

    _applyDrawerPadding() {
        const drawerPad = this._config.drawer_padding ?? DEFAULT_DRAWER_PADDING;
        const iconPad = this._config.icon_padding ?? DEFAULT_ICON_PADDING;
        if (this._drawerBox)
            this._drawerBox.set_style(`padding: ${drawerPad}px;`);

        if (this._config.mode === 'popup') {
            for (const entry of this._managed.values()) {
                if (entry.indicator && entry.container?.get_parent() === this._drawerBox)
                    this._applyEntryDrawerStyle(entry, iconPad);
            }
        }
    }

    _applyEntryDrawerStyle(entry, pad) {
        if (!entry.indicator)
            return;
        if (!entry.hasCustomStyle) {
            entry.origStyle = entry.indicator.get_style();
            entry.hasCustomStyle = true;
        }
        entry.indicator.set_style(
            `-natural-hpadding: ${pad}px; -minimum-hpadding: ${pad}px;`
        );

        const child = entry.indicator.get_first_child();
        if (child instanceof St.Widget) {
            if (entry.styledChild !== child) {
                if (entry.styledChild) {
                    try {
                        entry.styledChild.set_style(entry.origChildStyle ?? null);
                    } catch {
                        // Previous child may already be destroyed.
                    }
                }
                entry.styledChild = child;
                entry.origChildStyle = child.get_style();
            }
            child.set_style(`padding-top: ${pad}px; padding-bottom: ${pad}px;`);
        }
    }

    _restoreEntryStyle(entry) {
        if (entry.hasCustomStyle && entry.indicator) {
            try {
                entry.indicator.set_style(entry.origStyle ?? null);
            } catch {
                // Indicator may already be destroyed.
            }
            entry.hasCustomStyle = false;
            entry.origStyle = null;
        }
        if (entry.styledChild) {
            try {
                entry.styledChild.set_style(entry.origChildStyle ?? null);
            } catch {
                // Child may already be destroyed.
            }
            entry.styledChild = null;
            entry.origChildStyle = null;
        }
    }

    _updateIcon(isOpen = false) {
        if (!this._icon)
            return;

        if (this._config.mode === 'inline') {
            this._icon.icon_name = this._expanded
                ? 'pan-end-symbolic'
                : 'pan-start-symbolic';
        } else {
            this._icon.icon_name = isOpen
                ? 'pan-down-symbolic'
                : 'pan-up-symbolic';
        }
    }

    _loadConfig() {
        try {
            const file = Gio.File.new_for_path(this._configPath);
            if (!file.query_exists(null)) {
                this._config = {
                    mode: 'popup',
                    pinned: [],
                    drawer_padding: DEFAULT_DRAWER_PADDING,
                    icon_padding: DEFAULT_ICON_PADDING,
                    drawer_columns: DEFAULT_DRAWER_COLUMNS,
                };
                return;
            }
            const [ok, bytes] = file.load_contents(null);
            if (!ok)
                return;

            const text = new TextDecoder('utf-8').decode(bytes);
            const parsed = JSON.parse(text);
            const mode = parsed?.mode === 'inline' ? 'inline' : 'popup';
            const pinned = Array.isArray(parsed?.pinned)
                ? parsed.pinned
                    .filter(item => typeof item === 'string')
                    .map(item => item.trim().toLowerCase())
                    .filter(Boolean)
                : [];
            const rawPad = parsed?.drawer_padding;
            const drawer_padding = Number.isFinite(rawPad)
                ? Math.max(0, Math.min(MAX_DRAWER_PADDING, Math.round(rawPad)))
                : DEFAULT_DRAWER_PADDING;
            const rawIconPad = parsed?.icon_padding;
            const icon_padding = Number.isFinite(rawIconPad)
                ? Math.max(0, Math.min(MAX_ICON_PADDING, Math.round(rawIconPad)))
                : DEFAULT_ICON_PADDING;
            const rawColumns = parsed?.drawer_columns;
            const drawer_columns = Number.isFinite(rawColumns)
                ? Math.max(MIN_DRAWER_COLUMNS, Math.min(MAX_DRAWER_COLUMNS, Math.round(rawColumns)))
                : DEFAULT_DRAWER_COLUMNS;
            this._config = {
                mode,
                pinned,
                drawer_padding,
                icon_padding,
                drawer_columns,
            };
        } catch (e) {
            log(`linome-tray-group: failed to load config: ${e}`);
            this._config = {
                mode: 'popup',
                pinned: [],
                drawer_padding: DEFAULT_DRAWER_PADDING,
                icon_padding: DEFAULT_ICON_PADDING,
                drawer_columns: DEFAULT_DRAWER_COLUMNS,
            };
        }
    }

    _setupConfigMonitor() {
        try {
            const file = Gio.File.new_for_path(this._configPath);
            this._monitor = file.monitor_file(Gio.FileMonitorFlags.NONE, null);
            this._monitorSignalId = this._monitor.connect('changed', () => {
                if (this._reloadTimeoutId !== null)
                    GLib.source_remove(this._reloadTimeoutId);

                this._reloadTimeoutId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 150, () => {
                    this._reloadTimeoutId = null;
                    this._loadConfig();
                    this._applyDrawerPadding();
                    if (this._config.mode !== 'popup' && this._button?.menu.isOpen)
                        this._button.menu.close(false);
                    this._updateIcon(this._button?.menu.isOpen ?? false);
                    this._syncIndicators();
                    return GLib.SOURCE_REMOVE;
                });
            });
        } catch (e) {
            log(`linome-tray-group: unable to watch config file: ${e}`);
        }
    }

    _watchRightBox() {
        const rightBox = Main.panel._rightBox;
        if (!rightBox || rightBox === this._watchedRightBox)
            return;

        if (this._watchedRightBox && this._rightBoxSignalId !== null) {
            try {
                this._watchedRightBox.disconnect(this._rightBoxSignalId);
            } catch {
                // Ignore stale box disconnect failures.
            }
        }

        this._watchedRightBox = rightBox;
        this._rightBoxSignalId = rightBox.connect('child-added', () => {
            this._syncIndicators();
        });
    }

    _isPinned(indicatorId) {
        if (!this._config.pinned.length)
            return false;
        const lower = indicatorId.toLowerCase();
        return this._config.pinned.some(token => lower.includes(token));
    }

    _detachFromPanelMenuManager(entry) {
        if (entry.detachedFromPanelMenu || !entry.indicator?.menu || !this._indicatorMenuManager)
            return;

        Main.panel.menuManager.removeMenu(entry.indicator.menu);
        this._indicatorMenuManager.addMenu(entry.indicator.menu);
        entry.menuOpenId = entry.indicator.menu.connect('open-state-changed', (_menu, isOpen) => {
            if (!isOpen && this._button?.menu?.isOpen) {
                if (this._closeDrawerIdleId !== null)
                    GLib.source_remove(this._closeDrawerIdleId);

                this._closeDrawerIdleId = GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
                    this._closeDrawerIdleId = null;
                    if (this._button?.menu?.isOpen && !this._indicatorMenuManager?.activeMenu)
                        this._button.menu.close(true);
                    return GLib.SOURCE_REMOVE;
                });
            }
        });
        entry.detachedFromPanelMenu = true;
    }

    _reattachToPanelMenuManager(entry) {
        if (!entry.detachedFromPanelMenu)
            return;

        if (entry.menuOpenId !== null && entry.indicator?.menu) {
            try {
                entry.indicator.menu.disconnect(entry.menuOpenId);
            } catch {
                // Menu may already be destroyed.
            }
            entry.menuOpenId = null;
        }

        if (entry.indicator?.menu) {
            this._indicatorMenuManager?.removeMenu(entry.indicator.menu);
            Main.panel.menuManager.addMenu(entry.indicator.menu);
        }
        entry.detachedFromPanelMenu = false;
    }

    _isIndicatorVisible(entry) {
        return Boolean(entry?.indicator?.visible);
    }

    _detachHiddenFromDrawer(entry) {
        const {container, origParent} = entry;
        if (!container)
            return;

        const currentParent = container.get_parent();
        const targetParent = (origParent && origParent !== this._drawerBox)
            ? origParent
            : Main.panel._rightBox;

        if (currentParent === this._drawerBox && targetParent) {
            try {
                this._drawerBox.remove_child(container);
                targetParent.add_child(container);
            } catch {
                // Ignore if parent actor was destroyed.
            }
        }

        entry.gridCol = null;
        entry.gridRow = null;
        container.visible = false;
    }

    _restoreEntry(entry) {
        this._reattachToPanelMenuManager(entry);
        this._restoreEntryStyle(entry);
        const {container, origParent, destroyId, visibleId, indicator} = entry;
        if (visibleId !== null && indicator) {
            try {
                indicator.disconnect(visibleId);
            } catch {
                // Indicator may already be destroyed.
            }
            entry.visibleId = null;
        }
        if (destroyId !== null && container) {
            try {
                container.disconnect(destroyId);
            } catch {
                // Container may already be destroyed.
            }
        }

        if (!container)
            return;

        const currentParent = container.get_parent();
        const targetParent = (origParent && origParent !== this._drawerBox)
            ? origParent
            : Main.panel._rightBox;

        if (currentParent === this._drawerBox && targetParent) {
            try {
                this._drawerBox.remove_child(container);
                targetParent.add_child(container);
            } catch {
                // Ignore if parent actor was destroyed.
            }
        }

        entry.gridCol = null;
        entry.gridRow = null;
        container.visible = Boolean(entry.indicator?.visible);
    }

    _layoutDrawerGrid() {
        if (!this._drawerBox || !this._drawerLayout || this._config.mode !== 'popup')
            return;

        const cols = Math.max(
            MIN_DRAWER_COLUMNS,
            Math.min(MAX_DRAWER_COLUMNS, this._config.drawer_columns ?? DEFAULT_DRAWER_COLUMNS)
        );
        let idx = 0;
        for (const entry of this._managed.values()) {
            if (!entry.container || !this._isIndicatorVisible(entry))
                continue;
            const col = idx % cols;
            const row = Math.floor(idx / cols);
            const currentParent = entry.container.get_parent();
            if (currentParent !== this._drawerBox || entry.gridCol !== col || entry.gridRow !== row) {
                if (currentParent)
                    currentParent.remove_child(entry.container);
                this._drawerLayout.attach(entry.container, col, row, 1, 1);
                entry.gridCol = col;
                entry.gridRow = row;
            }
            idx++;
        }
    }

    _restoreAllIndicators() {
        for (const entry of this._managed.values())
            this._restoreEntry(entry);
        this._managed.clear();
    }

    _syncIndicators() {
        if (!this._button || !this._drawerBox || this._syncing)
            return;

        this._syncing = true;
        try {
            const statusArea = Main.panel.statusArea ?? {};
            const activeIds = new Set();

            for (const [id, indicator] of Object.entries(statusArea)) {
                if (!id.startsWith(INDICATOR_PREFIX) || !indicator || !indicator.container)
                    continue;

                const container = indicator.container;
                if (this._isPinned(id)) {
                    const existing = this._managed.get(id);
                    if (existing) {
                        this._restoreEntry(existing);
                        this._managed.delete(id);
                    } else {
                        container.visible = Boolean(indicator.visible);
                    }
                    continue;
                }

                activeIds.add(id);

                let entry = this._managed.get(id);
                if (!entry) {
                    const origParent = container.get_parent();
                    const destroyId = container.connect('destroy', () => {
                        const existing = this._managed.get(id);
                        if (existing?.visibleId !== null && existing?.indicator) {
                            try {
                                existing.indicator.disconnect(existing.visibleId);
                            } catch {
                                // Indicator may already be destroyed.
                            }
                            existing.visibleId = null;
                        }
                        this._managed.delete(id);
                        this._syncIndicators();
                    });
                    const visibleId = indicator.connect('notify::visible', () => {
                        this._syncIndicators();
                    });
                    entry = {
                        indicator,
                        container,
                        origParent,
                        destroyId,
                        visibleId,
                        menuOpenId: null,
                        detachedFromPanelMenu: false,
                        hasCustomStyle: false,
                        origStyle: null,
                        styledChild: null,
                        origChildStyle: null,
                        gridCol: null,
                        gridRow: null,
                    };
                    this._managed.set(id, entry);
                }

                const isVisible = this._isIndicatorVisible(entry);
                if (this._config.mode === 'popup') {
                    if (isVisible) {
                        this._detachFromPanelMenuManager(entry);
                        this._applyEntryDrawerStyle(entry, this._config.icon_padding);
                        container.visible = true;
                    } else {
                        this._detachHiddenFromDrawer(entry);
                    }
                } else {
                    this._reattachToPanelMenuManager(entry);
                    this._restoreEntryStyle(entry);
                    const currentParent = container.get_parent();
                    if (currentParent === this._drawerBox) {
                        const targetParent = entry.origParent ?? Main.panel._rightBox;
                        this._drawerBox.remove_child(container);
                        entry.gridCol = null;
                        entry.gridRow = null;
                        if (targetParent)
                            targetParent.add_child(container);
                    }
                    container.visible = this._expanded && isVisible;
                }
            }

            for (const [id, entry] of this._managed.entries()) {
                if (!activeIds.has(id)) {
                    this._restoreEntry(entry);
                    this._managed.delete(id);
                }
            }

            if (this._config.mode === 'popup')
                this._layoutDrawerGrid();

            let visibleCount = 0;
            for (const entry of this._managed.values()) {
                if (this._isIndicatorVisible(entry))
                    visibleCount++;
            }

            if (visibleCount === 0 && this._button.menu?.isOpen)
                this._button.menu.close(false);

            if (this._button.container)
                this._button.container.visible = visibleCount > 0;
        } finally {
            this._syncing = false;
        }
    }
}
