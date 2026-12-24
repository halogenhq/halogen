import type { Table, Widget } from './contract.gen';

// The most counts that stand beside a chart without being taller than it, or across a phone.
const MOST = 5;

// The chart above a list that shows beside the list's counts: those of its tabs, when every one of them counts its
// records. On a phone the counts are the tabs, so a tab without one would be missing there.
export function countsBandChart(table: Pick<Table, 'tabs'>, widgets: Widget[]): Widget | undefined {
    const tabs = table.tabs ?? [];
    if (tabs.length < 2 || tabs.length > MOST || !tabs.every((tab) => tab.badgeCount)) return undefined;
    return widgets.find((widget) => widget.component === 'ChartWidget' && !widget.visibleFrom);
}
