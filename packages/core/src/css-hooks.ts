import type { Density, Status, SubNavigationPosition } from './contract.gen';

// What a frozen CSS hook's value may be, the empty string of a part that its presence marks unless it says, a fixed set
// of words, a name from the schema (`name`) or a schema color (`color`), and the states that `HOOK_STATE` may give the
// part.
/** @internal */
export type CssHook = { values?: readonly string[] | 'name' | 'color'; states?: readonly string[] };

const STATUSES: Record<Status, true> = { success: true, warning: true, danger: true, info: true };
const DENSITIES: Record<Density, true> = { comfortable: true, compact: true };
const SUB_NAVIGATION: Record<SubNavigationPosition, true> = { start: true, end: true, top: true };
const DISCLOSURE = ['expanded', 'collapsed'] as const;
const CURRENT = ['active', 'inactive'] as const;

// The attribute that marks the labels of a chart's category axis, the dates of a trend or the names of a partition's
// groups: every renderer puts it on each label that it draws, so that a host's theme, or a screenshot's stylesheet that
// hides the day's dates, finds them.
/** @internal */
export const CHART_LABELS_HOOK = 'data-halogen-chart-labels';

// The attribute that gives a part of `CSS_HOOKS` its state, such as a navigation item's `active`.
/** @internal */
export const HOOK_STATE = 'data-halogen-state';

// The frozen CSS hooks (`docs/customization/design-tokens.md`): the `data-halogen-*` attributes that every renderer sets on the
// parts a theme restyles, the same in each, which are all of a renderer's markup that a theme may select. A hook joins
// in a minor release; a rename waits for a major, after a minor that sets both names.
/** @internal */
export const CSS_HOOKS = {
    'data-halogen-shell': { values: ['app', 'auth'] },
    'data-halogen-layout': {},
    'data-halogen-density': { values: Object.keys(DENSITIES) },
    'data-halogen-sidebar': { states: DISCLOSURE },
    'data-halogen-brand-logo': { values: ['light', 'dark'] },
    'data-halogen-topbar': {},
    'data-halogen-environment': { values: ['line', 'badge'] },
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
    'data-halogen-button': { values: ['solid', 'outline', 'link', 'icon', 'badge'] },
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
    [CHART_LABELS_HOOK]: {},
    'data-halogen-empty-state': {},
    'data-halogen-auth-card': {},
    'data-halogen-auth-page': {},
    'data-halogen-toast': { values: Object.keys(STATUSES) },
} as const satisfies Record<`data-halogen-${string}`, CssHook>;
