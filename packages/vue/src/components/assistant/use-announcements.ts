import type { ConversationMessage } from '@halogenhq/core';
import { answerText } from '@halogenhq/core/markdown';
import { announce } from '@ui-sdk/core';
import { watch } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// Once per run: that it works. Once per answer that the user saw at work: its words, as it ends. A conversation that
// opens again says nothing of the answers that it holds.
export function useAnnouncements(last: () => ConversationMessage | undefined, working: () => boolean) {
    const t = useTranslator();
    const panel = usePanel();
    let watched: string | null = null;
    watch(working, (works) => {
        if (works) announce(t('assistant.state.working'));
    });
    watch([last, working], ([message, works]) => {
        if (message?.role !== 'assistant') return;
        if (works) watched = message.id;
        const { status } = message.metadata;
        if (works || watched !== message.id || status === 'awaitingApproval') return;
        watched = null;
        if (status !== 'completed') return;
        const words = message.parts.flatMap((part) =>
            part.type === 'text' ? [answerText(part.text, panel.value.path)] : [],
        );
        const answer = words.join(' ').trim();
        announce(answer ? t('assistant.answer', { answer }) : t('assistant.answered'));
    });
}
