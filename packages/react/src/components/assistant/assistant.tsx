import type { ConversationMessage } from '@halogenhq/core';
import { answerText } from '@halogenhq/core/markdown';
import { announce } from '@ui-sdk/core';
import { ArrowRightIcon, LoaderCircleIcon } from 'lucide-react';
import { useCallback, useEffect, useLayoutEffect, useRef, type ReactNode, type RefCallback, type UIEvent } from 'react';
import { Composer } from '@/components/assistant/composer';
import { Message } from '@/components/assistant/message';
import { useConversation } from '@/components/assistant/use-conversation';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// A conversation with the assistant, in the side panel. The newest text stays in view while the user is at the end, and
// what the user sends or answers brings it back there. A run and its finished answer are announced once, never each
// word, and the composer's state line says that a proposal waits. While the run works, a row at the answer's place says
// so, until the answer shows its own progress. New conversation sits in the side panel's header, through `tools`. A
// button that sends, or that clears the conversation, leaves the page as it acts, so the composer takes the focus.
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

    const end = useFollowEnd(messages);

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
            <div ref={end.scroller} className="flex-1 overflow-y-auto p-4" onScroll={end.onScroll}>
                <div ref={end.content}>
                    {messages.length === 0 ? (
                        !conversation.opening && (
                            <Empty
                                onAsk={(text) => {
                                    focusComposer();
                                    end.follow();
                                    void session.send(text);
                                }}
                            />
                        )
                    ) : (
                        <ol className="flex flex-col gap-6">
                            {messages.map((message, index) => (
                                <li key={message.id}>
                                    <Message
                                        message={message}
                                        reading={reading && index === messages.length - 1}
                                        conversation={conversation.conversation?.id}
                                        conversationsUrl={assistant!.conversationsUrl}
                                        onAnswer={(answers) => {
                                            end.follow();
                                            void session.answer(answers);
                                        }}
                                    />
                                </li>
                            ))}
                            {working && !showsProgress(last) && (
                                <li className="flex items-center gap-2 text-muted-foreground">
                                    <LoaderCircleIcon aria-hidden="true" className="size-4 motion-safe:animate-spin" />
                                    {t('assistant.state.working')}
                                </li>
                            )}
                        </ol>
                    )}
                </div>
            </div>
            <Composer
                ref={composer}
                status={status}
                reading={reading}
                error={conversation.error}
                waiting={conversation.waiting}
                failure={conversation.failure}
                onSend={(text, context) => {
                    end.follow();
                    void session.send(text, context);
                }}
                onStop={() => void session.stop()}
                onRetry={() => {
                    const text = [...messages].reverse().find((message) => message.role === 'user');
                    const part = text?.parts.find((each) => each.type === 'text');
                    focusComposer();
                    end.follow();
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

// A late part, such as a chart, grows the thread after its message came, so the end follows sizes, not messages alone.
function useFollowEnd(messages: ConversationMessage[]) {
    const scroller = useRef<HTMLDivElement>(null);
    const content = useRef<HTMLDivElement>(null);
    const following = useRef(true);
    const top = useRef(0);
    const toEnd = useCallback(() => {
        const element = scroller.current;
        if (!element || !following.current) return;
        element.scrollTop = element.scrollHeight;
        top.current = element.scrollTop;
    }, []);
    useLayoutEffect(toEnd, [messages, toEnd]);
    useEffect(() => {
        if (!scroller.current || !content.current) return;
        const observer = new ResizeObserver(toEnd);
        observer.observe(scroller.current);
        observer.observe(content.current);
        return () => observer.disconnect();
    }, [toEnd]);
    return {
        scroller,
        content,
        follow: () => {
            following.current = true;
        },
        onScroll: (event: UIEvent<HTMLDivElement>) => {
            const { scrollTop, scrollHeight, clientHeight } = event.currentTarget;
            // Only the user scrolls up: the thread's own scroll goes down, and a part that grows keeps the position.
            if (scrollHeight - scrollTop - clientHeight < 24) following.current = true;
            else if (scrollTop < top.current) following.current = false;
            top.current = scrollTop;
        },
    };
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
