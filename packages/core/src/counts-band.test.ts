import { expect, test, vi } from 'vitest';
import type { TableTab, Widget } from './contract.gen';
import { countsBandChart, isBandOpen } from './counts-band';

const tab = (name: string, badgeCount = true): TableTab => ({ name, label: name, badgeCount });
const chart: Widget = { name: 'week', component: 'ChartWidget' };
const stats: Widget = { name: 'stats', component: 'StatsOverviewWidget' };

test('a chart above a list whose tabs all count stands beside the counts', () => {
    expect(countsBandChart({ tabs: [tab('all'), tab('due')] }, [stats, chart])).toBe(chart);
});

test('a list keeps its tabs and its chart apart when one of the tabs has no count, or none is there to count', () => {
    expect(countsBandChart({ tabs: [tab('all', false), tab('due')] }, [chart])).toBeUndefined();
    expect(countsBandChart({ tabs: [tab('all')] }, [chart])).toBeUndefined();
    expect(countsBandChart({}, [chart])).toBeUndefined();
    expect(countsBandChart({ tabs: [tab('all'), tab('due')] }, [stats])).toBeUndefined();
});

test('a chart that shows from a width of its own keeps its own card', () => {
    const wide: Widget = { ...chart, visibleFrom: 'lg' };
    expect(countsBandChart({ tabs: [tab('all'), tab('due')] }, [wide])).toBeUndefined();
});

test('the band starts folded in a narrow window, until the user chooses', () => {
    const kept = new Map<string, string>();
    vi.stubGlobal('localStorage', { getItem: (key: string) => kept.get(key) ?? null });
    const page = { panel: { path: '/admin' }, resource: { slug: 'posts' }, auth: { user: { id: 7 } } };
    expect(isBandOpen(page, true)).toBe(false);
    expect(isBandOpen(page, false)).toBe(true);
    kept.set('halogen:header-widgets:7:/admin/posts', 'open');
    expect(isBandOpen(page, true)).toBe(true);
    kept.set('halogen:header-widgets:7:/admin/posts', 'collapsed');
    expect(isBandOpen(page, false)).toBe(false);
    vi.unstubAllGlobals();
});
