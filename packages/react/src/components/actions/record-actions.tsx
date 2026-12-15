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
import { ActionGroupMenu, actionsOf } from '@/components/actions/action-group-menu';
import type { ActionRunner, RunOptions } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { builtinName } from '@/components/actions/builtin-actions';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { optimisticRows } from '@/lib/optimistic-rows';
import { toast } from '@/lib/toast';

type Props = {
    /** The schema's actions, such as the table's `recordActions`. */
    items: ActionItem[];
    /** What each action is on the record, by name. The record doesn't show an action without one. */
    states: Record<string, RecordActionState>;
    resource: Resource;
    record: ResourceRecord;
    /** The record's URL, under which its actions run. */
    recordUrl: string;
    /** The resource's URL, under which the actions that run on no record run, such as a page header's. */
    resourceUrl?: string;
    runner: ActionRunner;
    /** How an action's trigger shows when the action doesn't say. */
    view: ActionView;
    /** Classes beside the row's own, such as `flex-wrap` in a page's header. */
    className?: string;
    // A place that is a line of text, as an entry's suffix or a record's card, keeps the triggers that high.
    inline?: boolean;
    /** The keys of the table's selected records, which an action that reads the selection runs on. */
    selected?: string[];
    /**
     * The page prop that holds the table of the record's row when another page embeds the table, such as a relation
     * manager's `relationManager:comments`, whose records an optimistic action shows the outcome in. A list's rows are
     * the page's own `records`.
     */
    tableProp?: string;
};

/**
 * A record's actions in a page's header: each that the record shows, as its trigger or in its group's menu. An action
 * without a modal runs at once, spinning its trigger; one that asks for confirmation or has fields opens its modal
 * first. The built-in Edit and View are links to the record's pages, and the built-in Delete asks to confirm the
 * record's deletion. An action that the policy denies with `authorizationNotification` shows the denial as a toast, and
 * doesn't run.
 */
export function RecordActions(props: Props) {
    const { items, view, className, inline } = props;
    const { element, states, run, running } = useRecordRun(props);
    return (
        <div ref={element} className={cn('flex items-center justify-end gap-3', className)}>
            {items.map((item, index) => trigger(item, index, states, view, running, run, inline))}
        </div>
    );
}

/** A table's row actions in their two slots: the one shown inline, and the trailing menu of the others. */
export type RowSlots = { primary?: ActionItem; menu?: ActionGroup };

/**
 * How a table lays its rows' actions out, the same on every list. The row opens its record, so the built-in Edit and
 * View go in the trailing menu, unless the table's rows open nothing, as an embedded table's don't. One action may show
 * inline: the first that isn't a danger action, or a group that joins its buttons. Every other action goes in the
 * trailing menu, which keeps a single group's label and sections, so that a row never shows a destructive link.
 */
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

/** Whether the record shows any action of `item`. */
export function isShown(item: ActionItem, states: Record<string, RecordActionState>) {
    return actionsOf([item]).some((action) => states[action.name]);
}

type RowProps = Props & {
    slots: RowSlots;
    /** Which slots any row of the page fills, which every row keeps room for, so that the slots line up. */
    reserved: { primary: boolean; menu: boolean };
};

/**
 * A table's row actions in stable slots (see `rowSlots`): a slot that this row leaves empty, but another row fills,
 * keeps its room, so that the actions line up down the table.
 */
export function RowActions(props: RowProps) {
    const { view, slots, reserved, inline } = props;
    const { element, states, run, running } = useRecordRun(props);
    const slot = (item: ActionItem | undefined, isReserved: boolean, render: (item: ActionItem) => ReactNode) => {
        if (!item) return null;
        if (isShown(item, states)) return render(item);
        if (!isReserved) return null;
        // An invisible copy of the slot's trigger, which holds its width.
        const placeholder = Object.fromEntries(actionsOf([item]).map((action) => [action.name, {}]));
        return (
            <span className="invisible" aria-hidden>
                {trigger(item, 0, placeholder, view, undefined, () => {}, inline)}
            </span>
        );
    };
    return (
        <div ref={element} className="flex items-center justify-end gap-3">
            {slot(slots.primary, reserved.primary, (item) => trigger(item, 0, states, view, running, run, inline))}
            {slot(slots.menu, reserved.menu, (item) => trigger(item, 1, states, view, running, run, inline))}
        </div>
    );
}

/** An item's trigger: an action's own, or its group's menu or joined buttons. */
function trigger(
    item: ActionItem,
    index: number,
    states: Record<string, RecordActionState>,
    view: ActionView,
    running: string | undefined,
    run: (action: Action, trigger: HTMLElement | null) => void,
    inline?: boolean,
) {
    if ('group' in item)
        return (
            <ActionGroupMenu key={index} group={item} states={states} running={running} onRun={run} inline={inline} />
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

/**
 * How a record's actions run (see `recordActionRun`), with their shortcuts, which run on the row that holds the focus.
 */
function useRecordRun(props: Props) {
    const t = useTranslator();
    const { states, url, run } = recordActionRun(props, t);
    const actions = actionsOf(props.items);
    const running = actions.find((action) => props.runner.running === url(action))?.name;
    const element = useRef<HTMLDivElement>(null);
    useActionKeyBindings(actions, states, run, running, element);
    return { element, states, run, running };
}

/** What `recordActionRun` needs: the record's actions, what each is on it, and where and through what they run. */
export type RecordRunProps = Pick<
    Props,
    'items' | 'states' | 'resource' | 'record' | 'recordUrl' | 'resourceUrl' | 'runner' | 'selected' | 'tableProp'
>;

/**
 * How a record's actions run: what each is on the record, the URL that each runs at, and `run`. An action that reads
 * the table's selection posts the selected records' keys in its input, and waits, disabled with a hint, until records
 * are selected.
 */
export function recordActionRun(
    {
        items,
        states: given,
        resource,
        record,
        recordUrl,
        resourceUrl,
        runner,
        selected = [],
        tableProp,
    }: RecordRunProps,
    t: Translator,
) {
    const states = withSelection(given, actionsOf(items), selected, t);
    // An action that shows its page in a modal opens the page's URL; any other runs at its endpoint, the record's or,
    // for one that runs on no record, the resource's.
    const url = (action: Action) =>
        (action.inModal && states[action.name]?.url) ||
        `${action.resourceAction && resourceUrl ? resourceUrl : recordUrl}/actions/${encodeURIComponent(action.name)}`;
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
        runner.run(action, url(action), trigger, field ? { ...options, input: { [field]: selected } } : options);
    };
    return { states, url, run };
}

/**
 * What a page shows of `record` at once as an optimistic action runs on it: its row in the table that lists it, with
 * `patch` over its values, the record's own patch from its state or else the action's.
 */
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

/** `states`, with each shown action that reads the selection disabled while nothing is selected. */
function withSelection(
    states: Record<string, RecordActionState>,
    actions: Action[],
    selected: string[],
    t: Translator,
): Record<string, RecordActionState> {
    if (selected.length > 0) return states;
    const waiting = actions.filter((action) => action.selectedRecordsField && states[action.name]);
    if (waiting.length === 0) return states;
    const hint = { disabled: true, tooltip: t('table.selection.none') };
    return {
        ...states,
        ...Object.fromEntries(waiting.map((action) => [action.name, { ...states[action.name], ...hint }])),
    };
}

/**
 * The modal's wording on the record: its heading names the record, and the built-in Delete's says what goes, with a
 * button that names it.
 */
function wording(action: Action, resource: Resource, record: ResourceRecord, t: Translator): RunOptions {
    const title = recordTitle(resource, record);
    if (builtinName(action) !== 'delete') return { record: title };
    return {
        heading: t('table.delete.heading', { title }),
        description: t('table.delete.description', { label: resource.modelLabel }),
        submit: t('table.delete.submit', { label: resource.modelLabel }),
    };
}
