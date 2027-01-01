/** @module @internal */

// `@halogenhq/core/activity`: what an entry of a record's activity says.
import type { Action, ActivityChange, ActivityEntry, ResourceRecord } from './contract.gen';
import type { Translator } from './i18n';

export { changeOptionLabel, changeParts, type ChangeParts, heldItems, type ItemChange } from './activity-items';
export { valueText } from './field-text';

// With who or what acted as them: "Minh Nguyen via Claude", "Sam Rivera, by Minh Nguyen".
export function actorName(entry: ActivityEntry, t: Translator): string {
    const name = entry.actor?.name ?? t('activity.system');
    switch (entry.origin?.kind) {
        case 'mcp':
            return entry.origin.client ? t('activity.via', { name, client: entry.origin.client }) : name;
        case 'api':
            return t('activity.via_api', { name });
        case 'assistant':
            return t('activity.via_assistant', { name });
        case 'impersonation':
            return entry.origin.impersonator
                ? t('activity.by', { name, impersonator: entry.origin.impersonator })
                : t('activity.by_someone_else', { name });
        default:
            return name;
    }
}

// With how many other records its bulk run wrote.
export function activityLabel(entry: ActivityEntry, t: Translator): string {
    const others = (entry.batchSize ?? 1) - 1;
    return others < 1 ? entry.label : t('activity.with_others', { label: entry.label, count: others });
}

// The rows of the log, each named by its entry's record, or by what happened where it has none, instead of by its key.
export function withEntryTitles<T extends { data: ResourceRecord[] }>(entries: T): T {
    const data = entries.data.map((entry) => ({ ...entry, $title: String(entry.record ?? entry.label) }));
    return { ...entries, data };
}

// The button that exports the log, which the page has when its table has an exporter.
export const EXPORT_ACTIONS: Action[] = [
    { name: 'export', label: 'Export', requiresConfirmation: false, resourceAction: true },
];
export const EXPORT_STATES = { export: {} };

// In characters. A longer value shows behind a toggle.
const LONG_TEXT = 120;

export function isLongChange(change: ActivityChange): boolean {
    switch (change.component?.component) {
        case 'Textarea':
        case 'RichEditor':
        case 'MarkdownEditor':
        case 'CodeEditor':
        case 'KeyValue':
            return true;
        default:
            return [change.old, change.new].some((value) => typeof value === 'string' && value.length > LONG_TEXT);
    }
}
