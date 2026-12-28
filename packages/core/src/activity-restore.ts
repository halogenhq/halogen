import type { ActivityEntry, ActivityRestorePreview, ActivityRestoreWrite } from './contract.gen';
import { requestJson } from './writes';

// The changes of `entry` whose old values Restore puts back for the viewer.
/** @internal */
export function restorableFields(entry: Pick<ActivityEntry, 'changes' | 'restoreUrl'>): string[] {
    if (!entry.restoreUrl) return [];
    return entry.changes.filter((change) => change.restorable).map((change) => change.field);
}

// What restoring `fields` of `entry` would write on the record as it stands. Of the fields that the write would change,
// only those that the restore puts back remain: a hook's own change follows them.
/** @internal */
export async function previewRestore(
    entry: Pick<ActivityEntry, 'changes' | 'restoreUrl'>,
    fields: string[],
): Promise<ActivityRestorePreview> {
    if (!entry.restoreUrl || fields.length === 0) return { changes: [] };
    const params = fields.length === 1 ? { field: fields[0] } : undefined;
    const preview = await requestJson<ActivityRestorePreview>({
        method: 'get',
        url: entry.restoreUrl,
        params,
    });
    return {
        ...preview,
        changes: preview.changes.filter((change) => fields.includes(change.field)),
    };
}

// The body of a restore of `fields`, at the version that its preview read.
/** @internal */
export function restoreWrite(fields: string[], preview: ActivityRestorePreview): ActivityRestoreWrite | undefined {
    const [first, ...rest] = fields;
    if (first === undefined) return undefined;
    return preview.version === undefined
        ? { fields: [first, ...rest] }
        : { fields: [first, ...rest], version: preview.version };
}
