// `@halogenhq/core/ai-access`: what the clients and the tokens of an account may reach, in words.
import type { AiGrantSummary } from './contract.gen';
import type { MessageKey, Translator } from './i18n';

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
