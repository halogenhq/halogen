import {
    recordKey,
    recordTitle,
    type Action,
    type ActionGroup,
    type ActionItem,
    type ActionView,
    type RecordActionState,
    type Resource,
    type ResourceRecord,
    type Translator,
} from '@halogenhq/core';
import { useRef, type ReactNode } from 'react';
import { ActionGroupMenu, actionsOf, MenuItems, type MenuTarget } from '@/components/actions/action-group-menu';
import type { ActionRunner, RunOptions } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { optimisticRows } from '@/lib/optimistic-rows';
import { toast } from '@/lib/toast';

// Whether any record is selected, which the action's trigger shows, and the records' keys as the action runs.
export type SelectedRecords = { isEmpty: boolean; keys: () => string[] };

const NONE_SELECTED: SelectedRecords = { isEmpty: true, keys: () => [] };

type Props = {
    // Such as the table's `recordActions`.
    items: ActionItem[];
    // By the action's name. The record doesn't show an action without a state.
    states: Record<string, RecordActionState>;
    resource: Resource;
    record: ResourceRecord;
    // The record's actions run under it.
    recordUrl: string;
    // The actions that run on no record, such as a page header's, run under it.
    resourceUrl?: string;
    runner: ActionRunner;
    // For an action that doesn't say its own.
    view: ActionView;
    // Such as `flex-wrap` in a page's header.
    className?: string;
    // A place that is a line of text, as an entry's suffix or a record's card, keeps the triggers that high.
    inline?: boolean;
    // For an action that reads the table's selection.
    selected?: SelectedRecords;
    // The page prop of a table that another page embeds, such as a relation manager's `relationManager:comments`, whose
    // row shows an optimistic action's outcome. A list's rows are the page's own `records`.
    tableProp?: string;
};

// The built-in Edit and View are links to the record's pages. An action that the policy denies with
// `authorizationNotification` shows the denial as a toast, and doesn't run.
export function RecordActions(props: Props) {
    const { items, view, className, inline } = props;
    const { element, states, run, running } = useRecordRun(props);
    return (
        <div ref={element} className={cn('flex items-center justify-end gap-3', className)}>
            {items.map((item, index) => trigger(item, index, { states, view, running, run, inline }))}
        </div>
    );
}

export type RowSlots = { primary?: ActionItem; menu?: ActionGroup };

// The row opens its record, so the built-in Edit and View go in the trailing menu, unless the table's rows open
// nothing. One action may show inline: the first that isn't a danger action, or a group that joins its buttons, so that
// a row never shows a destructive link.
export function rowSlots(items: ActionItem[], rowsOpenRecords: boolean): RowSlots {
    const primary = items.find((item) =>
        'group' in item
            ? item.buttonGroup === true
            : item.color !== 'danger' &&
              builtinName(item) !== 'delete' &&
              !(rowsOpenRecords && (builtinName(item) === 'edit' || builtinName(item) === 'view')),
    );
    const rest = items.filter((item) => item !== primary);
    if (rest.length === 0) return { primary };
    const [only] = rest;
    const menu = rest.length === 1 && 'group' in only && !only.buttonGroup ? only : { group: rest };
    return { primary, menu };
}

export function isShown(item: ActionItem, states: Record<string, RecordActionState>) {
    return actionsOf([item]).some((action) => states[action.name]);
}

type RowProps = Props & {
    slots: RowSlots;
    // The slots that any row of the page fills, which every row keeps room for, so that they line up.
    reserved: { primary: boolean; menu: boolean };
};

// A slot that this row leaves empty, but another row fills, keeps its room (see `rowSlots`).
export function RowActions(props: RowProps) {
    const { view, slots, reserved, inline } = props;
    const { element, states, run, running } = useRecordRun(props);
    const drawn = { states, view, running, run, inline, row: recordKey(props.resource, props.record) };
    const slot = (item: ActionItem | undefined, isReserved: boolean, render: (item: ActionItem) => ReactNode) => {
        if (!item) return null;
        if (isShown(item, states)) return render(item);
        if (!isReserved) return null;
        // An invisible copy of the slot's trigger, which holds its width.
        const placeholder = Object.fromEntries(actionsOf([item]).map((action) => [action.name, {}]));
        return (
            <span className="invisible" aria-hidden>
                {trigger(item, 0, { ...drawn, states: placeholder, running: undefined, run: () => {} })}
            </span>
        );
    };
    return (
        <div ref={element} className="flex items-center justify-end gap-3">
            {slot(slots.primary, reserved.primary, (item) => trigger(item, 0, drawn))}
            {slot(slots.menu, reserved.menu, (item) => trigger(item, 1, drawn))}
        </div>
    );
}

type Drawn = {
    states: Record<string, RecordActionState>;
    view: ActionView;
    running: string | undefined;
    run: (action: Action, trigger: HTMLElement | null) => void;
    inline?: boolean;
    // The key of the table's row that they are on.
    row?: string;
};

function trigger(item: ActionItem, index: number, { states, view, running, run, inline, row }: Drawn) {
    if ('group' in item)
        return (
            <ActionGroupMenu
                key={index}
                group={item}
                states={states}
                running={running}
                onRun={run}
                inline={inline}
                row={row}
            />
        );
    return (
        states[item.name] && (
            <ActionTrigger
                key={item.name}
                action={item}
                state={states[item.name]}
                view={view}
                running={running === item.name}
                onRun={(element) => run(item, element)}
                inline={inline}
            />
        )
    );
}

// The shortcuts run on the row that holds the focus.
function useRecordRun(props: Props) {
    const t = useTranslator();
    const { states, run, running } = recordActionRun(props, t);
    const element = useRef<HTMLDivElement>(null);
    useActionKeyBindings(actionsOf(props.items), states, run, running, element);
    return { element, states, run, running };
}

// What a menu that a table's rows share shows on the row that opened it.
export function RowMenuItems({
    group,
    trigger,
    ...props
}: RecordRunProps & { group: ActionGroup; trigger: MenuTarget['trigger'] }) {
    const { states, run, running } = recordActionRun(props, useTranslator());
    return (
        <MenuItems
            items={group.group}
            states={states}
            running={running}
            onRun={(action) => run(action, trigger.current)}
        />
    );
}

export type RecordRunProps = Pick<
    Props,
    'items' | 'states' | 'resource' | 'record' | 'recordUrl' | 'resourceUrl' | 'runner' | 'selected' | 'tableProp'
>;

// An action that reads the table's selection posts the selected records' keys in its input, and waits, disabled with a
// hint, until records are selected.
export function recordActionRun(
    {
        items,
        states: given,
        resource,
        record,
        recordUrl,
        resourceUrl,
        runner,
        selected = NONE_SELECTED,
        tableProp,
    }: RecordRunProps,
    t: Translator,
) {
    const states = selected.isEmpty ? awaitingSelection(given, actionsOf(items), t) : given;
    const url = (action: Action) => actionUrl(action, states, recordUrl, resourceUrl);
    const run = (action: Action, trigger: HTMLElement | null) => {
        const denial = states[action.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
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
        };
        runner.run(action, url(action), trigger, field ? { ...options, input: { [field]: selected.keys() } } : options);
    };
    const running = actionsOf(items).find((action) => runner.running === url(action))?.name;
    return { states, run, running };
}

// An action that shows its page in a modal opens the page's URL; any other runs at its endpoint, the record's or, for
// one that runs on no record, the resource's.
export function actionUrl(
    action: Action,
    states: Record<string, RecordActionState>,
    recordUrl: string,
    resourceUrl?: string,
) {
    return (
        (action.inModal && states[action.name]?.url) ||
        `${action.resourceAction && resourceUrl ? resourceUrl : recordUrl}/actions/${encodeURIComponent(action.name)}`
    );
}

// What an optimistic action shows at once: the record's own patch from its state, or else the action's, over the row's
// values.
function optimisticRow(
    resource: Resource,
    record: ResourceRecord,
    patch: RecordActionState['optimistic'],
    tableProp: string | undefined,
): RunOptions['optimistic'] {
    if (!patch) return undefined;
    const keyName = resource.recordRouteKeyName;
    const key = String(record[keyName]);
    return optimisticRows(keyName, (each) => each === key, patch, tableProp);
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

// The built-in Delete's says what goes, with a button that names it.
function wording(action: Action, resource: Resource, record: ResourceRecord, t: Translator): RunOptions {
    const title = recordTitle(resource, record);
    if (builtinName(action) !== 'delete') return { record: title };
    return {
        heading: t('table.delete.heading', { title }),
        description: t('table.delete.description', { label: resource.modelLabel }),
        submit: t('table.delete.submit', { label: resource.modelLabel }),
    };
}
