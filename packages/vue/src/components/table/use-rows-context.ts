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
    menusOf,
} from '@halogenhq/core/action-items';
import { actionsOf, actionUrl } from '@halogenhq/core/action-run';
import {
    forwardToRowLink,
    isRowClick,
    ROW_PROPS,
    rowTint,
    type RowRules,
    type Selection,
    type RowState,
    type RecordNesting,
    sameRow,
} from '@halogenhq/core/table';
import type { Row } from '@tanstack/vue-table';
import { computed, shallowRef, type ComputedRef, type ShallowRef } from 'vue';
import type { ActionRunner } from '@/components/actions/action-runner';
import type { RecordRunProps } from '@/components/actions/record-actions';
import type { RowsContext } from '@/components/table/data-table-cells';
import type { DataTableSlots, ListProps } from '@/components/table/data-table-props';
import type { useRowExpansion } from '@/components/table/use-row-expansion';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import type { ListFeatures } from '@/lib/table-features';
import { useRowKeyBindings } from '@/lib/use-action-key-bindings';
import { useSnapshot } from '@/lib/use-snapshot';

const ROW_ACTIONS_LABELED_FROM: ContainerSize = '4xl';

const NO_STATES: RecordActionStates[string] = {};

export type ListRow = Row<ListFeatures, ResourceRecord>;

export type RowStateOf = (row: ListRow) => RowState;

type Options = {
    // The list's element, which the shortcuts of its rows look for the focus in.
    list: ShallowRef<HTMLElement | null>;
    resource: ComputedRef<Resource>;
    // The resource's address, which its records' are under, and the list's own.
    base: ComputedRef<string>;
    listBase: ComputedRef<string>;
    // The list's query, which the links to its records carry.
    carried: ComputedRef<string | undefined>;
    panelPath: () => string;
    runner: ActionRunner;
    selection: Selection;
    shownRows: ComputedRef<ListRow[]>;
    columns: ComputedRef<{ links: string[]; title: string | undefined }>;
    // A card's links take the focus themselves, since a card has no row to take it.
    cards: ComputedRef<boolean>;
    infinite: ComputedRef<boolean>;
    rules: ComputedRef<RowRules>;
    expansion: ReturnType<typeof useRowExpansion>;
    drawExpansion: DataTableSlots['expansion'];
    hasRowHooks: ComputedRef<boolean>;
    nesting: ComputedRef<RecordNesting | undefined>;
    // The column that the tree's levels show in.
    treeColumn: ComputedRef<string | undefined>;
    // The rows move by their handles, and set what a click on them does aside.
    reordering: ComputedRef<boolean>;
    // Previews the record whose route key is given in the View modal.
    onPreview: (key: string) => void;
};

// What a list's rows share, one object for the list's life, and what each row shows of its record, which keeps its
// identity while it stays the same, so that a visit draws the rows it changed.
export function useRowsContext(
    props: Pick<ListProps, 'records' | 'embedded'> & Required<Pick<ListProps, 'recordActions' | 'recordVersions'>>,
    {
        list,
        resource,
        base,
        listBase,
        carried,
        panelPath,
        runner,
        selection,
        shownRows,
        columns,
        cards,
        infinite,
        rules,
        expansion,
        drawExpansion,
        hasRowHooks,
        nesting,
        treeColumn,
        reordering,
        onPreview,
    }: Options,
): { rows: RowsContext; stateOf: RowStateOf } {
    const t = useTranslator();
    const runnerFor = (record: ResourceRecord) => props.embedded?.runnerFor(record) ?? runner;

    const tableActions = computed(() => actionsOf(resource.value.table.recordActions));
    const read = (row: ListRow): RowState => {
        const record = row.original;
        const url = props.embedded?.recordUrl(record) ?? recordUrl(base.value, resource.value, record);
        const actions = (!reordering.value && props.recordActions[row.id]) || NO_STATES;
        const canSelect = rules.value.isSelectable(record);
        const running = runnerFor(record).running.value;
        return {
            key: row.id,
            record,
            title: recordTitle(resource.value, record),
            url,
            target: reordering.value ? null : rules.value.rowTarget(record),
            actions,
            running:
                (tableActions.value.some((action) => actionUrl(action, actions, url) === running) && running) || null,
            canSelect,
            canUpdate:
                !reordering.value &&
                !props.embedded &&
                resource.value.table.readOnly !== true &&
                rules.value.allows(record, 'update'),
            clicks: !reordering.value && rules.value.clicks(record, canSelect),
            opens: reordering.value ? null : rules.value.rowAction(record),
            expands: expansion.rowExpands(record),
            expanded: expansion.rowExpands(record) && !!expansion.expanded.value[row.id],
            tree: nesting.value?.place(row.id) ?? null,
        };
    };
    const states = computed((previous?: Map<string, RowState>) => {
        const next = new Map<string, RowState>();
        for (const row of shownRows.value) {
            const state = read(row);
            const held = previous?.get(row.id);
            next.set(row.id, held && sameRow(held, state) ? held : state);
        }
        return next;
    });
    const stateOf = (row: ListRow) => states.value.get(row.id) ?? read(row);

    // A row's actions with an icon show it alone, with their label as its name and tooltip, until the table is as wide
    // as `ROW_ACTIONS_LABELED_FROM`, unless they set where their labels show themselves.
    const rowItems = computed(() =>
        resource.value.table.recordActions.map((item): ActionItem =>
            'group' in item ? item : { ...item, labeledFrom: item.labeledFrom ?? ROW_ACTIONS_LABELED_FROM },
        ),
    );
    // The rows' actions take the same slots on every row, which a slot keeps that any row of the page fills. Edit and
    // View only show inline where no row opens its record, as in a table without a record URL.
    const rowsOpenRecords = computed(() => props.records.data.some((record) => rules.value.rowTarget(record) !== null));
    const slotsNow = () => rowSlots(rowItems.value, rowsOpenRecords.value);
    // The server evaluates a computed anew after each part that it waits for, and a shared menu is known by its group's
    // identity, so the server's stay the first ones.
    const slots = import.meta.env.SSR ? shallowRef(slotsNow()) : computed(slotsNow);
    const menus = computed(() => {
        const items = [slots.value.primary, slots.value.menu].filter((item) => item !== undefined);
        return [...new Set(items.flatMap(menusOf))];
    });
    const fills = (item: ActionItem | undefined) =>
        !!item &&
        props.records.data.some((record) =>
            hasShownAction(item, props.recordActions[rules.value.key(record)] ?? NO_STATES),
        );
    const hasPrimary = computed(() => fills(slots.value.primary));
    const hasMenu = computed(() => fills(slots.value.menu));
    const reserved = computed(() => ({ primary: hasPrimary.value, menu: hasMenu.value }));

    const selected = useSnapshot(selection, (snapshot) => snapshot);
    // For an action that reads the selection as it runs, and waits, disabled, for one: what shows it draws again as the
    // selection starts and ends.
    const isEmpty = computed(() => selected.value.keys.size === 0);
    const chosen: SelectedRecords = {
        get isEmpty() {
            return isEmpty.value;
        },
        keys: () => [...selection.getSnapshot().keys],
    };
    const readsSelection = computed(() => tableActions.value.some((action) => action.selectedRecordsField));

    const runOf = ({ actions, record, url, running }: RowState, given?: SelectedRecords): RecordRunProps => ({
        items: rowItems.value,
        states: actions,
        resource: resource.value,
        record,
        recordUrl: url,
        list: carried.value,
        runner: { run: (...args) => runnerFor(record).run(...args), running },
        selected: given,
        selection,
        tableProp: props.embedded?.prop,
    });
    // Those that any row shows.
    const keyed = computed(() =>
        tableActions.value.filter(
            ({ name, keyBindings }) =>
                keyBindings &&
                props.records.data.some((record) => props.recordActions[rules.value.key(record)]?.[name]),
        ),
    );
    useRowKeyBindings(keyed, list, (key) => {
        const row = shownRows.value.find(({ id }) => id === key);
        return row ? recordActionRun(runOf(stateOf(row), chosen), t, toast) : null;
    });

    const selectableRows = () =>
        shownRows.value.filter((row) => rules.value.isSelectable(row.original)).map((row) => row.id);
    const columnAction: RowsContext['columnAction'] = (row, name) => {
        const action = tableActions.value.find((candidate) => candidate.name === name);
        if (!action) return null;
        const { states, run } = recordActionRun(runOf(row, action.selectedRecordsField ? chosen : undefined), t, toast);
        if (!states[name] || states[name].disabled) return null;
        return { label: actionLabel(action, t), run: (trigger) => run(action, trigger) };
    };
    const tree = computed(() =>
        nesting.value ? { column: treeColumn.value, toggle: nesting.value.toggle, focusable: reordering.value } : null,
    );
    const rows: RowsContext = {
        selection,
        get selected() {
            return selected.value;
        },
        selectRow: (key, isSelected, range) => selection.toggle(key, isSelected, range ? selectableRows() : undefined),
        get choosesOne() {
            return props.embedded?.choosing?.multiple === false;
        },
        get linkColumns() {
            return columns.value.links;
        },
        get title() {
            return columns.value.title;
        },
        get tree() {
            return tree.value;
        },
        get withoutLinks() {
            return !!props.embedded?.choosing;
        },
        actionsOf: (row) => runOf(row, readsSelection.value ? chosen : undefined),
        get slots() {
            return slots.value;
        },
        get reserved() {
            return reserved.value;
        },
        get hasHooks() {
            return hasRowHooks.value;
        },
        get menus() {
            return menus.value;
        },
        get panelPath() {
            return panelPath();
        },
        get focusableLinks() {
            return cards.value;
        },
        edit: (row, column) => {
            if (!row.canUpdate || cellState(row.record, column)?.disabled === true) return null;
            const { slug, recordRouteKeyName } = resource.value;
            const name = encodeURIComponent(column);
            return {
                url: `${recordUrl(listBase.value, resource.value, row.record)}/columns/${name}`,
                optionsUrl: `${listBase.value}/columns/${name}/options`,
                slug,
                keyName: recordRouteKeyName,
                key: row.key,
                // A write that waited for another sends the version that the latest visit brought.
                version: () => props.recordVersions[row.key],
                // A reload of every page that the list joined would lose its scroll, so the write reloads its row.
                only: infinite.value ? ROW_PROPS : undefined,
            };
        },
        columnAction,
        get infolist() {
            return expansion.infolist.value;
        },
        get listBase() {
            return listBase.value;
        },
        expansionId: expansion.expansionId,
        toggleExpanded: expansion.toggleExpanded,
        drawExpansion,
        tint: (record, index, surface) =>
            rowTint(record, index, { striped: resource.value.table.striped === true, surface }),
        click: (event, row) => {
            const { recordClick } = rules.value;
            if (recordClick === 'page' && row.opens === null)
                return forwardToRowLink(event.currentTarget as HTMLElement, event);
            if (event.type !== 'click' || !isRowClick(event.currentTarget as HTMLElement, event) || !row.clicks) return;
            if (row.opens !== null) columnAction(row, row.opens)?.run(event.currentTarget as HTMLElement);
            else if (recordClick === 'select') selection.toggleRow(row.key);
            else if (recordClick === 'expand') expansion.toggleExpanded(row.key);
            else onPreview(row.key);
        },
    };
    return { rows, stateOf };
}
