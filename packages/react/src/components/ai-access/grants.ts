import type { AiGrantSummary, MessageKey, Translator } from '@halogenhq/core';

// The page's props show the list without the revoked grant.
export const VISIT = { preserveScroll: true, preserveState: true } as const;

// Each scope's label and what it lets a client do, by its wire name.
const SCOPES = {
    read: ['ai.scopes.read', 'ai.scopes.read_description'],
    write: ['ai.scopes.write', 'ai.scopes.write_description'],
    delete: ['ai.scopes.delete', 'ai.scopes.delete_description'],
    actions: ['ai.scopes.actions', 'ai.scopes.actions_description'],
} as const satisfies Record<string, readonly [MessageKey, MessageKey]>;

// The wire name for a scope that this renderer doesn't know yet.
export function scopeText(t: Translator, scope: string, part: 0 | 1 = 0) {
    return scope in SCOPES ? t(SCOPES[scope as keyof typeof SCOPES][part]) : scope;
}

export function grantText(t: Translator, { scopes, resources, tenants }: AiGrantSummary) {
    const reach = resources ? resources.join(', ') : t('ai.all_resources');
    return [scopes.map((scope) => scopeText(t, scope)).join(', '), reach, tenants?.join(', ')]
        .filter(Boolean)
        .join(' · ');
}
