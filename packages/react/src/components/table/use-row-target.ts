import {
    recordKey,
    type BulkActionNames,
    type RecordAbilities,
    type RecordAbility,
    type RecordActionStates,
    type Records,
    type RecordUrls,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { rowTarget } from '@halogenhq/core/table';
import { useMemo } from 'react';

type Options = {
    resource: Resource;
    records: Records;
    can: RecordAbilities;
    recordUrls: RecordUrls;
    recordActions: RecordActionStates;
    // The list's query, which the links to its records carry.
    list?: string;
    bulkActions: BulkActionNames;
    base: string;
    panelPath: string;
    embedded: boolean;
    editInModal?: { url: (record: ResourceRecord) => string; only: string[] };
    expands: boolean;
};

export type RowRules = ReturnType<typeof useRowTarget>;

// Where each of a list's rows leads, whether its record can be selected, and whether a click on it does more than
// follow its link.
export function useRowTarget({
    resource,
    records,
    can,
    recordUrls,
    recordActions,
    list,
    bulkActions,
    base,
    panelPath,
    embedded,
    editInModal,
    expands,
}: Options) {
    return useMemo(() => {
        const key = (record: ResourceRecord) => recordKey(resource, record);
        const allows = (record: ResourceRecord, ability: RecordAbility) => can[key(record)]?.includes(ability) ?? false;
        const target = (record: ResourceRecord) =>
            rowTarget({ resource, record, base, panelPath, recordUrls, can, list, editInModal, embedded });
        // A record can be selected when it allows one of the table's bulk actions, or any record of a selectable table
        // whose page offers an action that reads the selection.
        const readers = actionsOf(resource.table.recordActions).filter((action) => action.selectedRecordsField);
        const readsSelection =
            resource.table.selectable === true &&
            records.data.some((record) => readers.some((action) => recordActions[key(record)]?.[action.name]));
        const isSelectable = (record: ResourceRecord) => readsSelection || Object.hasOwn(bulkActions, key(record));
        const recordClick = resource.table.recordClick ?? 'page';
        const clicks = (record: ResourceRecord, canSelect: boolean) =>
            (recordClick === 'select' && canSelect) ||
            (recordClick === 'expand' && expands) ||
            (recordClick === 'preview' && !embedded && allows(record, 'view'));
        return {
            key,
            allows,
            rowTarget: target,
            isSelectable,
            selectable: records.data.some(isSelectable),
            clicks,
        };
    }, [
        resource,
        records,
        can,
        recordUrls,
        recordActions,
        list,
        bulkActions,
        base,
        panelPath,
        embedded,
        editInModal,
        expands,
    ]);
}
