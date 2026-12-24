import type { ActivityEntry, Translator } from '@halogenhq/core';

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
