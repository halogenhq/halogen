import type { ConversationMessage } from '@halogenhq/core';
import { answerText } from '@halogenhq/core/markdown';
import { announce } from '@ui-sdk/core';
import { untrack } from 'svelte';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context.svelte';

// Once per run: that it works. Once per answer that the user saw at work: its words, as it ends. A conversation that
// opens again says nothing of the answers that it holds.
export function useAnnouncements(last: () => ConversationMessage | undefined, working: () => boolean) {
    const t = useTranslator();
    const panel = usePanel();
    let watched: string | null = null;
    let worked = untrack(working);
    $effect(() => {
        const works = working();
        if (works && !worked) untrack(() => announce(t('assistant.state.working')));
        worked = works;
    });
    $effect(() => {
        const message = last();
        const works = working();
        if (message?.role !== 'assistant') return;
        if (works) watched = message.id;
        const { status } = message.metadata;
        if (works || watched !== message.id || status === 'awaitingApproval') return;
        watched = null;
        if (status !== 'completed') return;
        untrack(() => {
            const words = message.parts.flatMap((part) =>
                part.type === 'text' ? [answerText(part.text, panel.current.path)] : [],
            );
            const answer = words.join(' ').trim();
            announce(answer ? t('assistant.answer', { answer }) : t('assistant.answered'));
        });
    });
}
