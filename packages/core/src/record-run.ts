import { actionsOf, actionUrl, type RunOptions } from './action-run';
import { builtinLabel, builtinName } from './builtin-actions';
import type {
    Action,
    ActionItem,
    ActionRecord,
    Notification,
    RecordActionState,
    Resource,
    ResourceRecord,
} from './contract.gen';
import type { Translator } from './i18n';
import { optimisticRows } from './optimistic-rows';
import { recordKey, recordTitle } from './record';
import { withList } from './record-navigation';
import type { Selection } from './table-selection';
import { pathOf } from './url';

// Whether any record is selected, which the action's trigger shows, and the records' keys as the action runs.
export type SelectedRecords = { isEmpty: boolean; keys: () => string[] };

// The built-ins that take the record out of its list.
const REMOVES = new Set<string | undefined>(['delete', 'force-delete', 'detach', 'dissociate']);

const NONE_SELECTED: SelectedRecords = { isEmpty: true, keys: () => [] };

// What the runs on a record read of its resource. A page that shows none of its rows has no table.
export type RunResource = Pick<Resource, 'slug' | 'modelLabel' | 'recordRouteKeyName'> &
    Partial<Pick<Resource, 'recordTitleAttribute' | 'table'>>;

// The record of a record page's header, as the View page's header takes its own.
export function pageRecord({ resource, key, title, modelLabel }: ActionRecord): {
    resource: RunResource;
    record: ResourceRecord;
} {
    return { resource: { slug: resource, modelLabel, recordRouteKeyName: 'key' }, record: { key, $title: title } };
}

export type RecordRunOptions = {
    // Such as the table's `recordActions`.
    items: ActionItem[];
    // By the action's name. The record doesn't show an action without a state.
    states: Record<string, RecordActionState>;
    resource: RunResource;
    record: ResourceRecord;
    // The record's actions run under it.
    recordUrl: string;
    // The query of the list that its pages lead through, which their links carry.
    list?: string;
    // The actions that run on no record, such as a page header's, run under it.
    resourceUrl?: string;
    // The page's, as `createActionRun` gives them.
    runner: {
        run: (action: Action, url: string, trigger: HTMLElement | null, options?: RunOptions) => void;
        readonly running: string | null | undefined;
    };
    // For an action that reads the table's selection.
    selected?: SelectedRecords;
    // The list's, which a record that its own action removes leaves.
    selection?: Pick<Selection, 'drop'>;
    // The page prop of a table that another page embeds, such as a relation manager's `relationManager:comments`, whose
    // row shows an optimistic action's outcome. A list's rows are the page's own `records`.
    tableProp?: string;
};

export type RecordRun = {
    // By the action's name. One without a state isn't shown.
    states: Record<string, RecordActionState>;
    run: (action: Action, trigger: HTMLElement | null) => void;
    running: string | undefined;
};

// An action that reads the table's selection posts the selected records' keys in its input, and waits, disabled with a
// hint, until records are selected.
export function recordActionRun(
    {
        items,
        states: given,
        resource,
        record,
        recordUrl,
        list,
        resourceUrl,
        runner,
        selected = NONE_SELECTED,
        selection,
        tableProp,
    }: RecordRunOptions,
    t: Translator,
    notify: (notification: Notification) => void,
): RecordRun {
    const linked = list === undefined ? given : withLists(given, actionsOf(items), recordUrl, list);
    const states = selected.isEmpty ? awaitingSelection(linked, actionsOf(items), t) : linked;
    const url = (action: Action) => actionUrl(action, states, recordUrl, resourceUrl);
    const run = (action: Action, trigger: HTMLElement | null) => {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return notify({ status: 'danger', title: denial });
        const field = action.selectedRecordsField;
        const options = {
            ...wording(action, resource, record, t),
            key: action.resourceAction && resourceUrl ? undefined : recordKey(resource, record),
            version: states[action.name]?.version,
            optimistic: optimisticRow(
                resource,
                record,
                states[action.name]?.optimistic ?? action.optimistic,
                tableProp,
            ),
            ...(selection &&
                REMOVES.has(builtinName(action)) && { onSuccess: () => selection.drop(recordKey(resource, record)) }),
        };
        runner.run(action, url(action), trigger, field ? { ...options, input: { [field]: selected.keys() } } : options);
    };
    const running = actionsOf(items).find((action) => runner.running === url(action))?.name;
    return { states, run, running };
}

// A relation manager's header, which runs its own actions as `own` does, and those of `owned` on the owner.
export function managerHeaderRun(
    actions: Action[],
    owned: RecordRun,
    own: { run: RecordRun['run']; running: string | undefined },
): RecordRun {
    return {
        states: { ...Object.fromEntries(actions.map(({ name }) => [name, {}])), ...owned.states },
        run: (action, trigger) => (owned.states[action.name] ? owned : own).run(action, trigger),
        running: owned.running ?? own.running,
    };
}

// What an optimistic action shows at once: the record's own patch from its state, or else the action's, over the row's
// values.
function optimisticRow(
    resource: RunResource,
    record: ResourceRecord,
    patch: RecordActionState['optimistic'],
    tableProp: string | undefined,
): RunOptions['optimistic'] {
    if (!patch) return undefined;
    const key = recordKey(resource, record);
    return optimisticRows(resource, (each) => each === key, patch, tableProp);
}

function withLists(
    states: Record<string, RecordActionState>,
    actions: Action[],
    recordUrl: string,
    list: string,
): Record<string, RecordActionState> {
    const linked = { ...states };
    for (const action of actions) {
        const state = states[action.name];
        if (!state?.url) continue;
        // A built-in's page is the panel's, whatever origin the application's own URL names.
        const url = builtinName(action) ? pathOf(state.url) : state.url;
        linked[action.name] = { ...state, url: withList(url, recordUrl, list) };
    }
    return linked;
}

// An action that reads the selection is disabled while nothing is selected.
function awaitingSelection(
    states: Record<string, RecordActionState>,
    actions: Action[],
    t: Translator,
): Record<string, RecordActionState> {
    const waiting = actions.filter((action) => action.selectedRecordsField && states[action.name]);
    if (waiting.length === 0) return states;
    const hint = { disabled: true, tooltip: t('table.selection.none') };
    return {
        ...states,
        ...Object.fromEntries(waiting.map((action) => [action.name, { ...states[action.name], ...hint }])),
    };
}

// The built-in Delete's says what goes, with a button that names it. A label of the host's words both.
function wording(action: Action, resource: RunResource, record: ResourceRecord, t: Translator): RunOptions {
    const title = recordTitle(resource, record);
    const builtin = builtinName(action);
    if (builtin !== 'delete' && builtin !== 'force-delete') return { record: title };
    const description = t('table.delete.description', { label: resource.modelLabel });
    if (builtin === 'force-delete' || builtinLabel(action, t) === undefined) return { record: title, description };
    return {
        heading: t('table.delete.heading', { title }),
        description,
        submit: t('table.delete.submit', { label: resource.modelLabel }),
    };
}

export function onRecord(action: Action, state: RecordActionState | undefined): Action {
    if (!state) return action;
    return {
        ...action,
        label: state.label ?? action.label,
        icon: state.icon ?? action.icon,
        color: state.color ?? action.color,
        badge: state.badge ?? action.badge,
    };
}
