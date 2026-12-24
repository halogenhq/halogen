import type { AiGrantSummary, MessageKey, Translator } from '@halogenhq/core';

// The page's props show the list without the revoked grant.
export const VISIT = { preserveScroll: true, preserveState: true } as const;

// Each scope's label, by its wire name.
const SCOPES = {
    read: 'ai.scopes.read',
    write: 'ai.scopes.write',
    delete: 'ai.scopes.delete',
    actions: 'ai.scopes.actions',
} as const satisfies Record<string, MessageKey>;

// The wire name for a scope that this renderer doesn't know yet.
export function scopeText(t: Translator, scope: string) {
    return scope in SCOPES ? t(SCOPES[scope as keyof typeof SCOPES]) : scope;
}

export function grantText(t: Translator, { scopes, resources, tenants }: AiGrantSummary) {
    const reach = resources ? resources.join(', ') : t('ai.all_resources');
    return [scopes.map((scope) => scopeText(t, scope)).join(', '), reach, tenants?.join(', ')]
        .filter(Boolean)
        .join(' · ');
}
