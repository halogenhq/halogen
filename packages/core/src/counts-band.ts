import type { Table, Widget } from './contract.gen';
import { pageStorageKey, readJson } from './user-storage';

// The most counts that stand beside a chart without being taller than it, or across a phone.
const MOST = 5;

// Under this width of the window, the chart would stand under the counts and push the list down, so it starts folded.
/** @internal */
export const BAND_FOLDS_BELOW = '2xl';

// The name under which the browser keeps whether the widgets above a page are "open" or "collapsed".
/** @internal */
export const WIDGETS_FOLD = 'header-widgets';

// Whether the band's chart shows as its page opens, in a window that is `narrow` or not.
export function isBandOpen(page: Parameters<typeof pageStorageKey>[1], narrow: boolean): boolean {
    const chosen = readJson(pageStorageKey(WIDGETS_FOLD, page), 'text');
    return chosen ? chosen === 'open' : !narrow;
}

// The chart above a list that shows beside the list's counts: those of its tabs, when every one of them counts its
// records. On a phone the counts are the tabs, so a tab without one would be missing there.
export function countsBandChart(table: Pick<Table, 'tabs'>, widgets: Widget[]): Widget | undefined {
    const tabs = table.tabs ?? [];
    if (tabs.length < 2 || tabs.length > MOST || !tabs.every((tab) => tab.badgeCount)) return undefined;
    return widgets.find((widget) => widget.component === 'ChartWidget' && !widget.visibleFrom);
}
