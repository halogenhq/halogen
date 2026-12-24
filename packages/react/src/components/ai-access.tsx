import type { AiAccessState } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { Clients } from '@/components/ai-access/clients';
import { Tokens } from '@/components/ai-access/tokens';
import { sectionId } from '@/components/fields/section';
import { Section } from '@/components/patterns/section';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The page sends no `aiAccess` prop in a panel that keeps no personal access tokens and has no OAuth server.
export function AiAccessContent() {
    const { aiAccess } = usePage<{ aiAccess?: AiAccessState | null }>().props;
    return aiAccess ? <AiAccess state={aiAccess} /> : null;
}

// On another user's View page, an admin sees and revokes the user's tokens and clients, and creates none.
export function AiAccess({ state }: { state: AiAccessState }) {
    const t = useTranslator();
    return (
        // A region, which a page reaches among its others.
        // The user's own sits on their profile, beside its heading as the profile's sections do.
        <Section
            id={sectionId(t('ai.title'))}
            role="region"
            aside={state.isOwn}
            title={t('ai.title')}
            description={t(state.isOwn ? 'ai.description' : 'ai.record_description')}
        >
            <div
                className={cn(
                    '-mx-(--card-spacing) -mb-(--card-spacing) flex flex-col divide-y',
                    state.isOwn ? '-mt-(--card-spacing)' : 'border-t',
                )}
            >
                {state.tokensUrl && <Tokens state={state} url={state.tokensUrl} />}
                {state.clientsUrl && <Clients state={state} url={state.clientsUrl} />}
            </div>
        </Section>
    );
}
