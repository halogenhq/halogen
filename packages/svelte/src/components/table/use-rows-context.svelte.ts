import {
    cellState,
    recordTitle,
    recordUrl,
    type ActionItem,
    type ContainerSize,
    type RecordActionStates,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import {
    actionLabel,
    hasShownAction,
    recordActionRun,
    rowSlots,
    type SelectedRecords,
    type RecordRunOptions,
} from '@halogenhq/core/action-items';
import { actionsOf, actionUrl } from '@halogenhq/core/action-run';
import { isRowClick, ROW_PROPS, rowTint, type RowRules, type Selection } from '@halogenhq/core/table';
import type { Row } from '@tanstack/svelte-table';
import { menusOf } from '@/components/actions/action-group-menu';
import type { RunnerState } from '@/components/actions/action-runner';
import { forwardToRowLink, sameRow, type RowsContext, type RowState } from '@/components/table/data-table-cells';
import type { DataTableSlots, ListProps } from '@/components/table/data-table-props';
import type { RecordNesting } from '@/components/table/use-record-tree.svelte';
import type { RowExpansion } from '@/components/table/use-row-expansion.svelte';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import type { ListFeatures } from '@/lib/table-features';
import { useRowKeyBindings } from '@/lib/use-action-key-bindings.svelte';
import { useSnapshot } from '@/lib/use-snapshot.svelte';

const ROW_ACTIONS_LABELED_FROM: ContainerSize = '4xl';

const NO_STATES: RecordActionStates[string] = {};

export type ListRow = Row<ListFeatures, ResourceRecord>;

export type RowStateOf = (row: ListRow) => RowState;

type Options = {
    // The list's element, which the shortcuts of its rows look for the focus in.
    readonly list: HTMLElement | null;
    readonly resource: Resource;
    // The resource's address, which its records' are under, and the list's own.
    readonly base: string;
    readonly listBase: string;
    // The list's query, which the links to its records carry.
    readonly carried: string | undefined;
    readonly panelPath: string;
    runner: RunnerState;
    selection: Selection;
    readonly shownRows: ListRow[];
    readonly columns: { links: string[]; title: string | undefined };
    // A card's links take the focus themselves, since a card has no row to take it.
    readonly cards: boolean;
    readonly infinite: boolean;
    readonly rules: RowRules;
    expansion: RowExpansion;
    readonly drawExpansion: DataTableSlots['expansion'];
    readonly hasRowHooks: boolean;
    readonly nesting: RecordNesting | undefined;
    // The column that the tree's levels show in.
    readonly treeColumn: string | undefined;
    // The rows move by their handles, and set what a click on them does aside.
    readonly reordering: boolean;
    // Previews the record whose route key is given in the View modal.
    onPreview: (key: string) => void;
};

// What a list's rows share, one object for the list's life, and what each row shows of its record, which keeps its
// identity while it stays the same, so that a visit draws the rows it changed.
export function useRowsContext(
    props: Pick<ListProps, 'records' | 'embedded'> & Required<Pick<ListProps, 'recordActions' | 'recordVersions'>>,
    options: Options,
): { rows: RowsContext; stateOf: RowStateOf } {
    const { selection, expansion } = options;
    const t = useTranslator();
    const runnerFor = (record: ResourceRecord) => props.embedded?.runnerFor(record) ?? options.runner;

    const tableActions = $derived(actionsOf(options.resource.table.recordActions));
    const read = (row: ListRow): RowState => {
        const record = row.original;
        const url = props.embedded?.recordUrl(record) ?? recordUrl(options.base, options.resource, record);
        const actions = (!options.reordering && props.recordActions[row.id]) || NO_STATES;
        const canSelect = options.rules.isSelectable(record);
        const running = runnerFor(record).running;
        return {
            key: row.id,
            record,
            title: recordTitle(options.resource, record),
            url,
            target: options.reordering ? null : options.rules.rowTarget(record),
            actions,
            running: (tableActions.some((action) => actionUrl(action, actions, url) === running) && running) || null,
            canSelect,
            canUpdate:
                !options.reordering &&
                !props.embedded &&
                options.resource.table.readOnly !== true &&
                options.rules.allows(record, 'update'),
            clicks: !options.reordering && options.rules.clicks(record, canSelect),
            opens: options.reordering ? null : options.rules.rowAction(record),
            expands: expansion.rowExpands(record),
            expanded: expansion.rowExpands(record) && expansion.isExpanded(row.id),
            tree: options.nesting?.place(row.id) ?? null,
        };
    };
    let previous: Map<string, RowState> | undefined;
    const states = $derived.by(() => {
        const next = new Map<string, RowState>();
        for (const row of options.shownRows) {
            const state = read(row);
            const held = previous?.get(row.id);
            next.set(row.id, held && sameRow(held, state) ? held : state);
        }
        previous = next;
        return next;
    });
    const stateOf = (row: ListRow) => states.get(row.id) ?? read(row);

    // A row's actions with an icon show it alone, with their label as its name and tooltip, until the table is as wide
    // as `ROW_ACTIONS_LABELED_FROM`, unless they set where their labels show themselves.
    const rowItems = $derived(
        options.resource.table.recordActions.map((item): ActionItem =>
            'group' in item ? item : { ...item, labeledFrom: item.labeledFrom ?? ROW_ACTIONS_LABELED_FROM },
        ),
    );
    // The rows' actions take the same slots on every row, which a slot keeps that any row of the page fills. Edit and
    // View only show inline where no row opens its record, as in a table without a record URL.
    const rowsOpenRecords = $derived(props.records.data.some((record) => options.rules.rowTarget(record) !== null));
    const slots = $derived(rowSlots(rowItems, rowsOpenRecords));
    const menus = $derived.by(() => {
        const items = [slots.primary, slots.menu].filter((item) => item !== undefined);
        return [...new Set(items.flatMap(menusOf))];
    });
    const fills = (item: ActionItem | undefined) =>
        !!item &&
        props.records.data.some((record) =>
            hasShownAction(item, props.recordActions[options.rules.key(record)] ?? NO_STATES),
        );
    const hasPrimary = $derived(fills(slots.primary));
    const hasMenu = $derived(fills(slots.menu));
    const reserved = $derived({ primary: hasPrimary, menu: hasMenu });

    const selected = useSnapshot(selection, (snapshot) => snapshot);
    // For an action that reads the selection as it runs, and waits, disabled, for one: what shows it draws again as the
    // selection starts and ends.
    const isEmpty = $derived(selected.current.keys.size === 0);
    const chosen: SelectedRecords = {
        get isEmpty() {
            return isEmpty;
        },
        keys: () => [...selection.getSnapshot().keys],
    };
    const readsSelection = $derived(tableActions.some((action) => action.selectedRecordsField));

    const runOf = ({ actions, record, url, running }: RowState, given?: SelectedRecords): RecordRunOptions => ({
        items: rowItems,
        states: actions,
        resource: options.resource,
        record,
        recordUrl: url,
        list: options.carried,
        runner: { run: (...args) => runnerFor(record).run(...args), running },
        selected: given,
        tableProp: props.embedded?.prop,
    });
    // Those that any row shows.
    const keyed = $derived(
        tableActions.filter(
            ({ name, keyBindings }) =>
                keyBindings &&
                props.records.data.some((record) => props.recordActions[options.rules.key(record)]?.[name]),
        ),
    );
    useRowKeyBindings(
        () => keyed,
        () => options.list,
        (key) => {
            const row = options.shownRows.find(({ id }) => id === key);
            return row ? recordActionRun(runOf(stateOf(row), chosen), t, toast) : null;
        },
    );

    const selectableRows = () =>
        options.shownRows.filter((row) => options.rules.isSelectable(row.original)).map((row) => row.id);
    const columnAction: RowsContext['columnAction'] = (row, name) => {
        const action = tableActions.find((candidate) => candidate.name === name);
        if (!action) return null;
        const { states, run } = recordActionRun(runOf(row, action.selectedRecordsField ? chosen : undefined), t, toast);
        if (!states[name] || states[name].disabled) return null;
        return { label: actionLabel(action, t), run: (trigger) => run(action, trigger) };
    };
    const tree = $derived(
        options.nesting
            ? { column: options.treeColumn, toggle: options.nesting.toggle, focusable: options.reordering }
            : null,
    );
    const rows: RowsContext = {
        selection,
        get selected() {
            return selected.current;
        },
        selectRow: (key, isSelected, range) => selection.toggle(key, isSelected, range ? selectableRows() : undefined),
        get choosesOne() {
            return props.embedded?.choosing?.multiple === false;
        },
        get linkColumns() {
            return options.columns.links;
        },
        get title() {
            return options.columns.title;
        },
        get tree() {
            return tree;
        },
        get withoutLinks() {
            return !!props.embedded?.choosing;
        },
        actionsOf: (row) => runOf(row, readsSelection ? chosen : undefined),
        get slots() {
            return slots;
        },
        get reserved() {
            return reserved;
        },
        get hasHooks() {
            return options.hasRowHooks;
        },
        get menus() {
            return menus;
        },
        get panelPath() {
            return options.panelPath;
        },
        get focusableLinks() {
            return options.cards;
        },
        edit: (row, column) => {
            if (!row.canUpdate || cellState(row.record, column)?.disabled === true) return null;
            const { slug, recordRouteKeyName } = options.resource;
            const name = encodeURIComponent(column);
            return {
                url: `${recordUrl(options.listBase, options.resource, row.record)}/columns/${name}`,
                optionsUrl: `${options.listBase}/columns/${name}/options`,
                slug,
                keyName: recordRouteKeyName,
                key: row.key,
                // A write that waited for another sends the version that the latest visit brought.
                version: () => props.recordVersions[row.key],
                // A reload of every page that the list joined would lose its scroll, so the write reloads its row.
                only: options.infinite ? ROW_PROPS : undefined,
            };
        },
        columnAction,
        get infolist() {
            return expansion.infolist;
        },
        get listBase() {
            return options.listBase;
        },
        expansionId: expansion.idOf,
        toggleExpanded: expansion.toggle,
        get drawExpansion() {
            return options.drawExpansion;
        },
        tint: (record, index, surface) =>
            rowTint(record, index, { striped: options.resource.table.striped === true, surface }),
        click: (event, row) => {
            const { recordClick } = options.rules;
            if (recordClick === 'page' && row.opens === null) return forwardToRowLink(event);
            if (event.type !== 'click' || !isRowClick(event.currentTarget as HTMLElement, event) || !row.clicks) return;
            if (row.opens !== null) columnAction(row, row.opens)?.run(event.currentTarget as HTMLElement);
            else if (recordClick === 'select') selection.toggleRow(row.key);
            else if (recordClick === 'expand') expansion.toggle(row.key);
            else options.onPreview(row.key);
        },
    };
    return { rows, stateOf };
}
