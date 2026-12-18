import type { ConversationMessage } from '@halogenhq/core';
import { announce } from '@ui-sdk/core';
import { ArrowRightIcon } from 'lucide-react';
import { useEffect, useRef, type ReactNode } from 'react';
import { Composer } from '@/components/assistant/composer';
import { Message } from '@/components/assistant/message';
import { useConversation } from '@/components/assistant/use-conversation';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// A conversation with the assistant, in the side panel. The newest text stays in view while the user is at the end, and
// a finished answer and a proposal that waits are announced once, never each word. New conversation sits in the side
// panel's header, through `tools`.
export function Assistant({ tools }: { tools: (content: ReactNode) => ReactNode }) {
    const t = useTranslator();
    const { assistant } = usePanel();
    const conversation = useConversation(assistant!.conversationsUrl);
    const { messages, reading, session } = conversation;
    const last = messages.at(-1);
    const status = last?.role === 'assistant' ? last.metadata.status : undefined;
    useAnnouncements(last);

    const end = useRef<HTMLDivElement>(null);
    const atEnd = useRef(true);
    const scroller = useRef<HTMLDivElement>(null);
    useEffect(() => {
        if (atEnd.current) end.current?.scrollIntoView({ block: 'end' });
    }, [messages]);

    return (
        <div className="flex min-h-0 flex-1 flex-col" data-halogen-assistant="">
            {messages.length > 0 &&
                tools(
                    <Button variant="ghost" size="sm" onClick={conversation.restart} disabled={reading}>
                        {t('assistant.new')}
                    </Button>,
                )}
            <div
                ref={scroller}
                className="flex-1 overflow-y-auto p-4"
                onScroll={(event) => {
                    const { scrollTop, scrollHeight, clientHeight } = event.currentTarget;
                    atEnd.current = scrollHeight - scrollTop - clientHeight < 24;
                }}
            >
                {messages.length === 0 ? (
                    !conversation.opening && <Empty onAsk={(text) => void session.send(text)} />
                ) : (
                    <ol className="flex flex-col gap-6">
                        {messages.map((message, index) => (
                            <li key={message.id}>
                                <Message
                                    message={message}
                                    reading={reading && index === messages.length - 1}
                                    conversation={conversation.conversation?.id}
                                    conversationsUrl={assistant!.conversationsUrl}
                                    onAnswer={(answers) => void session.answer(answers)}
                                />
                            </li>
                        ))}
                    </ol>
                )}
                <div ref={end} />
            </div>
            <Composer
                status={status}
                reading={reading}
                error={conversation.error}
                failure={conversation.failure}
                onSend={(text, context) => void session.send(text, context)}
                onStop={() => void session.stop()}
                onRetry={() => {
                    const text = [...messages].reverse().find((message) => message.role === 'user');
                    const part = text?.parts.find((each) => each.type === 'text');
                    if (part?.type === 'text') void session.send(part.text);
                }}
            />
        </div>
    );
}

function Empty({ onAsk }: { onAsk: (text: string) => void }) {
    const t = useTranslator();
    const { assistant } = usePanel();
    return (
        <div className="flex flex-col gap-4 py-6">
            <p className="text-muted-foreground">{assistant?.description ?? t('assistant.empty')}</p>
            {assistant?.suggestions && assistant.suggestions.length > 0 && (
                <ul className="-mx-2 flex flex-col" aria-label={t('assistant.suggestions')}>
                    {assistant.suggestions.map((suggestion) => (
                        <li key={suggestion}>
                            <Button
                                variant="ghost"
                                className="h-auto min-h-control w-full justify-start py-1.5 text-start font-normal whitespace-normal"
                                onClick={() => onAsk(suggestion)}
                            >
                                <ArrowRightIcon
                                    data-icon="inline-start"
                                    aria-hidden="true"
                                    className="text-muted-foreground rtl:rotate-180"
                                />
                                {suggestion}
                            </Button>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}

// Once per answer: that it ended, or that it asks before it changes anything.
function useAnnouncements(last: ConversationMessage | undefined) {
    const t = useTranslator();
    const told = useRef<string | null>(null);
    const status = last?.role === 'assistant' ? last.metadata.status : undefined;
    useEffect(() => {
        if (!last || (status !== 'completed' && status !== 'awaitingApproval')) return;
        const key = `${last.id}:${status}`;
        if (told.current === key) return;
        told.current = key;
        announce(t(status === 'completed' ? 'assistant.answered' : 'assistant.asks'));
    }, [last, status, t]);
}
