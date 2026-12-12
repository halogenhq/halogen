import { isColor, type Density, type Status, type SubNavigationPosition } from '@halogenhq/core';
import type { Scene } from './scene';

/**
 * A frozen CSS hook: what its value may be, the empty string of a part that its presence marks unless it says, a fixed
 * set of words, a name from the schema (`name`) or a schema color (`color`), and the states that `data-halogen-state`
 * may give the part.
 */
type Hook = { values?: readonly string[] | 'name' | 'color'; states?: readonly string[] };

const STATUSES: Record<Status, true> = { success: true, warning: true, danger: true, info: true };
const DENSITIES: Record<Density, true> = { comfortable: true, compact: true };
const SUB_NAVIGATION: Record<SubNavigationPosition, true> = { start: true, end: true, top: true };
const DISCLOSURE = ['expanded', 'collapsed'] as const;
const CURRENT = ['active', 'inactive'] as const;

/**
 * The frozen CSS hooks (`docs/shared/css-hooks.md`): the `data-halogen-*` attributes that every renderer sets on the
 * parts a theme restyles, the same in each, which are all of a renderer's markup that a theme may select. A hook joins
 * in a minor release; a rename waits for a major, after a minor that sets both names.
 */
const CSS_HOOKS = {
    'data-halogen-shell': { values: ['app', 'auth'] },
    'data-halogen-layout': {},
    'data-halogen-density': { values: Object.keys(DENSITIES) },
    'data-halogen-sidebar': { states: DISCLOSURE },
    'data-halogen-topbar': {},
    'data-halogen-navigation': {},
    'data-halogen-navigation-group': { states: DISCLOSURE },
    'data-halogen-navigation-item': { states: CURRENT },
    'data-halogen-sub-navigation': { values: Object.keys(SUB_NAVIGATION) },
    'data-halogen-user-menu': { states: ['open', 'closed'] },
    'data-halogen-breadcrumbs': {},
    'data-halogen-page-header': {},
    'data-halogen-section': { states: DISCLOSURE },
    'data-halogen-card': {},
    'data-halogen-modal': {},
    'data-halogen-sheet': {},
    'data-halogen-button': { values: ['solid', 'outline', 'ghost', 'link', 'icon', 'badge'] },
    'data-halogen-badge': {},
    'data-halogen-color': { values: 'color' },
    'data-halogen-form': {},
    'data-halogen-field': { values: 'name', states: ['valid', 'invalid'] },
    'data-halogen-table': {},
    'data-halogen-table-header': {},
    'data-halogen-table-row': { states: ['selected', 'unselected'] },
    'data-halogen-table-cell': { values: 'name' },
    'data-halogen-tabs': {},
    'data-halogen-tab': { values: 'name', states: CURRENT },
    'data-halogen-widget': { values: 'name' },
    'data-halogen-stat': {},
    'data-halogen-chart-labels': {},
    'data-halogen-empty-state': {},
    'data-halogen-auth-card': {},
    'data-halogen-toast': { values: Object.keys(STATUSES) },
} as const satisfies Record<`data-halogen-${string}`, Hook>;

type CssHook = keyof typeof CSS_HOOKS;

/** The attribute that gives a part of `CSS_HOOKS` its state, such as a navigation item's `active`. */
const STATE = 'data-halogen-state';

function describe(element: Element): string {
    const hooks = [...element.attributes]
        .filter(({ name }) => name.startsWith('data-halogen-'))
        .map(({ name, value }) => (value ? `${name}="${value}"` : name));
    return `<${element.tagName.toLowerCase()} ${hooks.join(' ')}>`;
}

/**
 * What `root`'s elements get wrong of the frozen hooks: a `data-halogen-*` attribute that isn't one, a value that its
 * hook doesn't take, and a state on an element whose part has no such state.
 */
export function hookProblems(root: ParentNode): string[] {
    const problems: string[] = [];
    for (const element of root.querySelectorAll('*')) {
        const attributes = [...element.attributes].filter(({ name }) => name.startsWith('data-halogen-'));
        if (attributes.length === 0) continue;
        let states: readonly string[] | undefined;
        for (const { name, value } of attributes) {
            if (name === STATE) continue;
            if (!(name in CSS_HOOKS)) {
                problems.push(`${describe(element)}: ${name} isn't a frozen hook`);
                continue;
            }
            const hook: Hook = CSS_HOOKS[name as CssHook];
            if (Array.isArray(hook.values) && !hook.values.includes(value)) {
                problems.push(`${describe(element)}: ${name} takes ${hook.values.join(', ')}, not "${value}"`);
            }
            if (hook.values === 'color' && !isColor(value)) {
                problems.push(`${describe(element)}: ${name} takes a schema color, not "${value}"`);
            }
            if (hook.values === undefined && value !== '') {
                problems.push(`${describe(element)}: ${name} marks its part by its presence, and takes no value`);
            }
            states ??= hook.states;
        }
        const state = element.getAttribute(STATE);
        if (state === null) continue;
        if (!states) problems.push(`${describe(element)}: ${STATE} is on no part that has states`);
        else if (!states.includes(state)) {
            problems.push(`${describe(element)}: ${STATE} is one of ${states.join(', ')}, not "${state}"`);
        }
    }
    return problems;
}

/**
 * The hooks that `scene` must show in `root` and doesn't: a form's grid and its fields' wrappers, a list's region, its
 * header, rows and cells when it draws a table, or its empty state without records, its tabs with the open one active,
 * and each widget by its name, with a stats overview's stats once its data is there.
 */
export function missingHooks(scene: Scene, root: ParentNode): string[] {
    const missing: string[] = [];
    const want = (selector: string) => {
        if (root.querySelector(selector) === null) missing.push(selector);
    };
    if ('form' in scene) {
        want('[data-halogen-form]');
        if (root.querySelector('[data-halogen-form] :is(input, textarea, [role=combobox])')) {
            want('[data-halogen-field]');
        }
    }
    if ('resource' in scene && 'records' in scene && !('resourcePage' in scene)) {
        want('[data-halogen-table]');
        if (scene.records.length === 0) want('[data-halogen-empty-state]');
        else if (root.querySelector('table')) {
            want('[data-halogen-table-header]');
            want('[data-halogen-table-row]');
            want('[data-halogen-table-cell]');
        }
        if ((scene.resource.table.tabs?.length ?? 0) > 0) {
            want(`[data-halogen-tabs] [data-halogen-tab][${STATE}=active]`);
        }
    }
    const widgets = 'widgets' in scene ? scene.widgets : 'dashboard' in scene ? scene.dashboard.widgets : [];
    if ('data' in scene) {
        for (const widget of widgets) {
            // A widget's name is a wire ID of the naming rule, kebab-case, which needs no escaping in a selector.
            const frame = `[data-halogen-widget="${widget.name}"]`;
            want(frame);
            const data = scene.data[widget.name] as { stats?: unknown[] } | undefined;
            if (widget.component === 'StatsOverviewWidget' && (data?.stats?.length ?? 0) > 0) {
                want(`${frame} [data-halogen-stat]`);
            }
        }
    }
    return missing;
}
