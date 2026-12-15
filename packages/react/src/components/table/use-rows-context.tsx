import {
    cellState,
    colorClass,
    recordUrl,
    type ActionItem,
    type ContainerSize,
    type RecordActionStates,
    type RecordVersions,
    type Records,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { ROW_PROPS } from '@halogenhq/core/table';
import type { Row } from '@tanstack/react-table';
import { useLayoutEffect, useMemo, useRef } from 'react';
import { actionsOf } from '@/components/actions/action-group-menu';
import type { ActionRunner } from '@/components/actions/action-runner';
import { isShown, recordActionRun, RowActions, rowSlots } from '@/components/actions/record-actions';
import { RenderHook } from '@/components/render-hook';
import {
    forwardToRowLink,
    isRowClick,
    recordColor,
    recordLinkColumn,
    type RowsContextValue,
} from '@/components/table/data-table-cells';
import type { EmbeddedTable } from '@/components/table/data-table';
import type { RowRules } from '@/components/table/use-row-target';
import type { useRowExpansion } from '@/components/table/use-row-expansion';
import type { BulkSelection } from '@/hooks/use-bulk-selection';
import { useTranslator } from '@/lib/i18n';
import type { ListFeatures } from '@/lib/table-features';

const ROW_ACTIONS_LABELED_FROM: ContainerSize = '4xl';

const NO_STATES: RecordActionStates[string] = {};

type Options = {
    resource: Resource;
    records: Records;
    recordActions: RecordActionStates;
    recordVersions: RecordVersions;
    base: string;
    panelPath: string;
    embedded?: EmbeddedTable;
    runner: ActionRunner;
    selection: BulkSelection;
    shownRows: Row<ListFeatures, ResourceRecord>[];
    linkColumns: string[];
    title: string | undefined;
    // A card's links take the focus themselves, since a card has no row to take it.
    cards: boolean;
    infinite: boolean;
    rules: RowRules;
    expansion: ReturnType<typeof useRowExpansion>;
    hasRowHooks: boolean;
    // Previews the record whose route key is given in the View modal.
    onPreview: (key: string) => void;
};

// What the rows' cells read of a visit's records, which keeps its identity while they stay, so that the rows a render
// leaves as they were don't render again. What the rows only call as the user acts reads the latest render's.
export function useRowsContext({
    resource,
    records,
    recordActions,
    recordVersions,
    base,
    panelPath,
    embedded,
    runner,
    selection,
    shownRows,
    linkColumns,
    title,
    cards,
    infinite,
    rules,
    expansion,
    hasRowHooks,
    onPreview,
}: Options): RowsContextValue {
    const t = useTranslator();
    const latest = useRef({ run: runner.run, toggle: selection.toggle, onPreview });
    useLayoutEffect(() => {
        latest.current = { run: runner.run, toggle: selection.toggle, onPreview };
    });
    // The rows' versions as the latest visit sent them, which a write that waited for another sends.
    const versions = useRef(recordVersions);
    versions.current = recordVersions;
    // The rows' own runner keeps its identity while the action that spins stays.
    const rowRunner = useMemo<ActionRunner>(
        () => ({ run: (...args) => latest.current.run(...args), running: runner.running, modal: null }),
        [runner.running],
    );
    // A row's actions with an icon show it alone, with their label as its name and tooltip, until the table is as wide
    // as `ROW_ACTIONS_LABELED_FROM`, unless they set where their labels show themselves.
    const rowItems = useMemo(
        () =>
            resource.table.recordActions.map((item): ActionItem =>
                'group' in item ? item : { ...item, labeledFrom: item.labeledFrom ?? ROW_ACTIONS_LABELED_FROM },
            ),
        [resource.table.recordActions],
    );
    // The rows' actions take the same slots on every row, which a slot keeps that any row of the page fills. Edit and
    // View only show inline where no row opens its record, as in a table `without_record_url`.
    const rowsOpenRecords = useMemo(
        () => records.data.some((record) => rules.rowTarget(record) !== null),
        [records, rules],
    );
    const slots = useMemo(() => rowSlots(rowItems, rowsOpenRecords), [rowItems, rowsOpenRecords]);
    const reserved = useMemo(() => {
        const fills = (item: ActionItem | undefined) =>
            !!item && records.data.some((record) => isShown(item, recordActions[rules.key(record)] ?? NO_STATES));
        return { primary: fills(slots.primary), menu: fills(slots.menu) };
    }, [slots, records, recordActions, rules]);
    const { rowSelection } = selection;
    const { expands, expandToggle, expansion: expansionOf, toggleExpanded } = expansion;

    return useMemo(() => {
        const { key, allows, clicks } = rules;
        const selected = Object.keys(rowSelection).filter((id) => rowSelection[id]);
        const runnerFor = (record: ResourceRecord) => embedded?.runnerFor(record) ?? rowRunner;
        const recordUrlOf = (record: ResourceRecord) =>
            embedded?.recordUrl(record) ?? recordUrl(base, resource, record);
        const tableActions = actionsOf(resource.table.recordActions);
        const rowsByKey = new Map(shownRows.map((row) => [row.id, row]));
        const recordClick = resource.table.recordClick ?? 'page';
        return {
            target: rules.rowTarget,
            selectRow: (id, checked, range) =>
                latest.current.toggle(
                    id,
                    checked,
                    range,
                    shownRows.filter((row) => row.getCanSelect()).map((row) => row.id),
                ),
            linkColumn: (record) => recordLinkColumn(linkColumns, record),
            title,
            panelPath,
            focusableLinks: cards,
            newTab: resource.table.openRecordUrlInNewTab === true,
            columnAction: (record, name) => {
                const action = tableActions.find((candidate) => candidate.name === name);
                const { states, run } = recordActionRun(
                    {
                        items: resource.table.recordActions,
                        states: recordActions[key(record)] ?? NO_STATES,
                        resource,
                        record,
                        recordUrl: recordUrlOf(record),
                        runner: runnerFor(record),
                        selected,
                        tableProp: embedded?.prop,
                    },
                    t,
                );
                if (!action || !states[name] || states[name].disabled) return null;
                return { label: action.label, run: (trigger) => run(action, trigger) };
            },
            edit: (record, column) => {
                if (embedded || resource.table.readOnly === true || !allows(record, 'update')) return null;
                if (cellState(record, column.name)?.disabled === true) return null;
                const rowKey = key(record);
                return {
                    url: `${recordUrl(base, resource, record)}/columns/${encodeURIComponent(column.name)}`,
                    optionsUrl: `${base}/columns/${encodeURIComponent(column.name)}/options`,
                    slug: resource.slug,
                    keyName: resource.recordRouteKeyName,
                    key: rowKey,
                    version: () => versions.current[rowKey],
                    // A reload of every page that the list joined would lose its scroll, so the write reloads its row.
                    only: infinite ? ROW_PROPS : undefined,
                };
            },
            expandToggle,
            actions: (record, inline) => {
                const actions = (
                    <RowActions
                        items={rowItems}
                        states={recordActions[key(record)] ?? NO_STATES}
                        resource={resource}
                        record={record}
                        recordUrl={recordUrlOf(record)}
                        runner={runnerFor(record)}
                        view="link"
                        slots={slots}
                        reserved={reserved}
                        selected={selected}
                        tableProp={embedded?.prop}
                        inline={inline}
                    />
                );
                if (!hasRowHooks) return actions;
                return (
                    <div className="flex items-center justify-end gap-3">
                        <RenderHook hook="tableRecordActionsBefore" recordKey={key(record)} />
                        {actions}
                        <RenderHook hook="tableRecordActionsAfter" recordKey={key(record)} />
                    </div>
                );
            },
            expands,
            expansion: expansionOf,
            row: (record) => rowsByKey.get(key(record)),
            tint: (record, index) => {
                const color = recordColor(record);
                if (color) return colorClass(color, 'tint');
                return resource.table.striped && index % 2 === 1 ? 'bg-inset' : undefined;
            },
            clicks,
            click: (event, record, toggleSelected) => {
                if (recordClick === 'page') return forwardToRowLink(event);
                if (event.type !== 'click' || !isRowClick(event) || !clicks(record, true)) return;
                if (recordClick === 'select') toggleSelected();
                else if (recordClick === 'expand') toggleExpanded(key(record));
                else latest.current.onPreview(key(record));
            },
        };
    }, [
        rules,
        rowSelection,
        embedded,
        rowRunner,
        base,
        resource,
        shownRows,
        linkColumns,
        title,
        panelPath,
        cards,
        recordActions,
        t,
        infinite,
        expands,
        expandToggle,
        expansionOf,
        toggleExpanded,
        rowItems,
        slots,
        reserved,
        hasRowHooks,
    ]);
}
