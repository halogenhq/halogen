import { CSS_HOOKS, HOOK_STATE, isColor, type CssHook, type Widget } from '@halogenhq/core';
import type { Scene } from './case.gen';
import { isScene } from './scene-kind';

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
            if (name === HOOK_STATE) continue;
            if (!(name in CSS_HOOKS)) {
                problems.push(`${describe(element)}: ${name} isn't a frozen hook`);
                continue;
            }
            const hook: CssHook = CSS_HOOKS[name as keyof typeof CSS_HOOKS];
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
        const state = element.getAttribute(HOOK_STATE);
        if (state === null) continue;
        if (!states) problems.push(`${describe(element)}: ${HOOK_STATE} is on no part that has states`);
        else if (!states.includes(state)) {
            problems.push(`${describe(element)}: ${HOOK_STATE} is one of ${states.join(', ')}, not "${state}"`);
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
    if (isScene(scene, 'form')) {
        want('[data-halogen-form]');
        if (root.querySelector('[data-halogen-form] :is(input, textarea, [role=combobox])')) {
            want('[data-halogen-field]');
        }
    }
    if (isScene(scene, 'list')) {
        want('[data-halogen-table]');
        if (scene.records.length === 0) want('[data-halogen-empty-state]');
        else if (root.querySelector('table')) {
            want('[data-halogen-table-header]');
            want('[data-halogen-table-row]');
            want('[data-halogen-table-cell]');
        }
        if ((scene.resource.table.tabs?.length ?? 0) > 0) {
            want(`[data-halogen-tabs] [data-halogen-tab][${HOOK_STATE}=active]`);
        }
    }
    const placed: { widgets: Widget[]; data: Record<string, unknown> } = isScene(scene, 'widgets')
        ? scene
        : isScene(scene, 'dashboard')
          ? { widgets: scene.dashboard.widgets, data: scene.data }
          : { widgets: [], data: {} };
    for (const widget of placed.widgets) {
        // A widget's name is a wire ID of the naming rule, kebab-case, which needs no escaping in a selector.
        const frame = `[data-halogen-widget="${widget.name}"]`;
        want(frame);
        const data = placed.data[widget.name] as { stats?: unknown[] } | undefined;
        if (widget.component === 'StatsOverviewWidget' && (data?.stats?.length ?? 0) > 0) {
            want(`${frame} [data-halogen-stat]`);
        }
    }
    return missing;
}
