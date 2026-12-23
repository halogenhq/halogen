import type { ConversationMessage } from '@halogenhq/core';
import { answerText } from '@halogenhq/core/markdown';
import { announce } from '@ui-sdk/core';
import { ArrowDownIcon, MessageSquareTextIcon } from 'lucide-react';
import { useCallback, useEffect, useRef, type ReactNode, type RefCallback } from 'react';
import { Composer } from '@/components/assistant/composer';
import { Message } from '@/components/assistant/message';
import { useConversation } from '@/components/assistant/use-conversation';
import { Button } from '@/components/patterns/button';
import { Spinner } from '@/components/patterns/spinner';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import {
    MessageScroller,
    MessageScrollerButton,
    MessageScrollerContent,
    MessageScrollerItem,
    MessageScrollerProvider,
    MessageScrollerViewport,
} from '@/components/ui/message-scroller';
import { Trace, TraceIcon, TraceLine, TraceTitle } from '@/components/ui/trace';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// A conversation with the assistant, in the side panel. The scroller keeps the user's question in view as it goes, and
// follows the answer until the user scrolls up. A run and its finished answer are announced once, never each word, and
// the composer's state line says that a proposal waits, so the thread's own log says nothing. While the run works, a
// line at the answer's place says so, until the answer shows its own progress. New conversation sits in the side
// panel's header, through `tools`. A button that sends, or that clears the conversation, leaves the page as it acts, so
// the composer takes the focus.
export function Assistant({
    tools,
    composer: given,
}: {
    tools: (content: ReactNode) => ReactNode;
    composer?: RefCallback<HTMLTextAreaElement>;
}) {
    const t = useTranslator();
    const { assistant, path } = usePanel();
    const conversation = useConversation(assistant!.conversationsUrl);
    const { messages, reading, session } = conversation;
    const last = messages.at(-1);
    const status = last?.role === 'assistant' ? last.metadata.status : undefined;
    const working = reading || status === 'running';
    useAnnouncements(last, working, path);
    const box = useRef<HTMLTextAreaElement | null>(null);
    const composer = useCallback(
        (element: HTMLTextAreaElement | null) => {
            box.current = element;
            given?.(element);
        },
        [given],
    );
    const focusComposer = () => box.current?.focus();

    return (
        <div className="flex min-h-0 flex-1 flex-col" data-halogen-assistant="">
            {messages.length > 0 &&
                tools(
                    <Button
                        variant="ghost"
                        size="sm"
                        onClick={() => {
                            focusComposer();
                            conversation.restart();
                        }}
                        disabled={reading}
                    >
                        {t('assistant.new')}
                    </Button>,
                )}
            <div className="flex min-h-0 flex-1 flex-col">
                {messages.length > 0 ? (
                    <MessageScrollerProvider autoScroll>
                        <MessageScroller>
                            <MessageScrollerViewport aria-label={t('assistant.messages')}>
                                <MessageScrollerContent aria-live="off" className="p-4">
                                    {messages.map((message, index) => (
                                        <MessageScrollerItem
                                            key={message.id}
                                            messageId={message.id}
                                            scrollAnchor={message.role === 'user'}
                                        >
                                            <Message
                                                message={message}
                                                reading={reading && index === messages.length - 1}
                                                conversation={conversation.conversation?.id}
                                                conversationsUrl={assistant!.conversationsUrl}
                                                onAnswer={(answers) => void session.answer(answers)}
                                            />
                                        </MessageScrollerItem>
                                    ))}
                                    {working && !showsProgress(last) && (
                                        <MessageScrollerItem>
                                            <Trace>
                                                <TraceLine status="running">
                                                    <TraceIcon>
                                                        <Spinner />
                                                    </TraceIcon>
                                                    <TraceTitle>{t('assistant.state.working')}</TraceTitle>
                                                </TraceLine>
                                            </Trace>
                                        </MessageScrollerItem>
                                    )}
                                </MessageScrollerContent>
                            </MessageScrollerViewport>
                            <MessageScrollerButton>
                                <ArrowDownIcon />
                                <span className="sr-only">{t('assistant.latest')}</span>
                            </MessageScrollerButton>
                        </MessageScroller>
                    </MessageScrollerProvider>
                ) : (
                    !conversation.opening && (
                        <Start
                            onAsk={(text) => {
                                focusComposer();
                                void session.send(text);
                            }}
                        />
                    )
                )}
            </div>
            <Composer
                ref={composer}
                status={status}
                reading={reading}
                error={conversation.error}
                waiting={conversation.waiting}
                failure={conversation.failure}
                onSend={(text, context) => void session.send(text, context)}
                onStop={() => void session.stop()}
                onRetry={() => {
                    const text = [...messages].reverse().find((message) => message.role === 'user');
                    const part = text?.parts.find((each) => each.type === 'text');
                    focusComposer();
                    if (part?.type === 'text') void session.send(part.text);
                }}
            />
        </div>
    );
}

// A description of the host's own is in the panel's header already.
function Start({ onAsk }: { onAsk: (text: string) => void }) {
    const t = useTranslator();
    const { assistant } = usePanel();
    return (
        <Empty className="overflow-y-auto">
            <EmptyHeader>
                <EmptyMedia variant="icon">
                    <MessageSquareTextIcon aria-hidden="true" />
                </EmptyMedia>
                <EmptyTitle>{t('assistant.ask')}</EmptyTitle>
                {!assistant?.description && <EmptyDescription>{t('assistant.empty')}</EmptyDescription>}
            </EmptyHeader>
            {assistant?.suggestions && assistant.suggestions.length > 0 && (
                <EmptyContent>
                    <ul className="flex w-full flex-col gap-2" aria-label={t('assistant.suggestions')}>
                        {assistant.suggestions.map((suggestion) => (
                            <li key={suggestion}>
                                <Button
                                    variant="outline"
                                    className="h-auto min-h-8 w-full py-1.5 whitespace-normal"
                                    onClick={() => onAsk(suggestion)}
                                >
                                    {suggestion}
                                </Button>
                            </li>
                        ))}
                    </ul>
                </EmptyContent>
            )}
        </Empty>
    );
}

// The newest part of an answer that shows how it goes: its text as it comes, or a call that runs.
function showsProgress(message: ConversationMessage | undefined): boolean {
    const part = message?.role === 'assistant' ? message.parts.at(-1) : undefined;
    return (
        (part?.type === 'text' && part.state === 'streaming') ||
        (part?.type === 'dynamic-tool' && (part.state === 'input-available' || part.state === 'approval-responded'))
    );
}

// Once per run: that it works. Once per answer that the user saw at work: its words, as it ends. A conversation that
// opens again says nothing of the answers that it holds.
function useAnnouncements(last: ConversationMessage | undefined, working: boolean, path: string) {
    const t = useTranslator();
    const watched = useRef<string | null>(null);
    const status = last?.role === 'assistant' ? last.metadata.status : undefined;
    useEffect(() => {
        if (working) announce(t('assistant.state.working'));
    }, [working, t]);
    useEffect(() => {
        if (last?.role !== 'assistant') return;
        if (working) watched.current = last.id;
        if (working || watched.current !== last.id || status === 'awaitingApproval') return;
        watched.current = null;
        if (status !== 'completed') return;
        const words = last.parts.flatMap((part) => (part.type === 'text' ? [answerText(part.text, path)] : []));
        const answer = words.join(' ').trim();
        announce(answer ? t('assistant.answer', { answer }) : t('assistant.answered'));
    }, [last, working, status, path, t]);
}
