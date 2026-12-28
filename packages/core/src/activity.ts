/** @module @internal */

// `@halogenhq/core/activity`: what an entry of a record's activity says.
import type { ActivityChange, ActivityEntry } from './contract.gen';
import type { Translator } from './i18n';

export { changeOptionLabel, changeParts, type ChangeParts, heldItems, type ItemChange } from './activity-items';

// With the client that acted as them: "Minh Nguyen via Claude".
export function actorName(entry: ActivityEntry, t: Translator): string {
    const name = entry.actor?.name ?? t('activity.system');
    switch (entry.origin?.kind) {
        case 'mcp':
            return entry.origin.client ? t('activity.via', { name, client: entry.origin.client }) : name;
        case 'api':
            return t('activity.via_api', { name });
        case 'assistant':
            return t('activity.via_assistant', { name });
        default:
            return name;
    }
}

// With a bulk run's record count.
export function activityLabel(entry: ActivityEntry, t: Translator): string {
    return entry.batchSize == null ? entry.label : t('activity.batch', { label: entry.label, count: entry.batchSize });
}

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
