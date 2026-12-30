import type { ConversationMessage } from '@halogenhq/core';
import { showsProgress } from '@halogenhq/core/assistant';
import { answerText } from '@halogenhq/core/markdown';
import { announce } from '@ui-sdk/core';
import { ArrowRightIcon, SquarePenIcon } from 'lucide-react';
import { useCallback, useEffect, useRef, type ReactNode, type RefCallback } from 'react';
import { Composer } from '@/components/assistant/composer';
import { ConversationHistory } from '@/components/assistant/conversation-history';
import { Message } from '@/components/assistant/message';
import { StateLine } from '@/components/assistant/state-line';
import { useConversation } from '@/components/assistant/use-conversation';
import { Button } from '@/components/patterns/button';
import { Spinner } from '@/components/patterns/spinner';
import { NameTip } from '@/components/patterns/tip';
import {
    MessageScroller,
    MessageScrollerContent,
    MessageScrollerItem,
    MessageScrollerProvider,
    MessageScrollerViewport,
    useMessageScroller,
} from '@/components/ui/message-scroller';
import { Trace, TraceIcon, TraceLine, TraceTitle } from '@/components/ui/trace';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

type Props = {
    tools: (content: ReactNode) => ReactNode;
    composer?: RefCallback<HTMLTextAreaElement>;
};

// A conversation with the assistant, in the side panel. The newest text stays in view while the user is at the end, and
// what the user sends or answers brings it back there. A run and its finished answer are announced once, never each
// word, and the state line under the last message says that a proposal waits, so the thread's own log says nothing. While the run
// works, a line at the answer's place says so, until the answer shows its own progress. New conversation and the user's
// earlier ones sit in the side panel's header, through `tools`. A button that sends, or that clears the conversation, leaves the page as it
// acts, so the composer takes the focus.
export function Assistant(props: Props) {
    return (
        <MessageScrollerProvider autoScroll>
            <Conversation {...props} />
        </MessageScrollerProvider>
    );
}

function Conversation({ tools, composer: given }: Props) {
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
    const { scrollToEnd } = useMessageScroller();
    const line = (
        <StateLine
            status={status}
            working={working}
            error={conversation.error}
            waiting={conversation.waiting}
            failure={conversation.failure}
            onRetry={() => {
                const text = [...messages].reverse().find((message) => message.role === 'user');
                const part = text?.parts.find((each) => each.type === 'text');
                focusComposer();
                scrollToEnd();
                if (part?.type === 'text') void session.send(part.text);
            }}
        />
    );

    return (
        <div className="flex min-h-0 flex-1 flex-col" data-halogen-assistant="">
            {tools(
                <>
                    {messages.length > 0 && (
                        <NameTip
                            name={t('assistant.new')}
                            render={
                                <Button
                                    variant="ghost"
                                    size="icon-sm"
                                    onClick={() => {
                                        focusComposer();
                                        conversation.restart();
                                    }}
                                    disabled={reading}
                                    focusableWhenDisabled
                                />
                            }
                        >
                            <SquarePenIcon aria-hidden="true" />
                        </NameTip>
                    )}
                    <ConversationHistory
                        conversationsUrl={assistant!.conversationsUrl}
                        current={conversation.conversation?.id}
                        onOpen={conversation.open}
                        onDeleted={conversation.restart}
                        focusComposer={focusComposer}
                    />
                </>,
            )}
            <div className="flex min-h-0 flex-1 flex-col">
                {messages.length > 0 ? (
                    <MessageScroller>
                        <MessageScrollerViewport aria-label={t('assistant.messages')}>
                            <MessageScrollerContent aria-live="off" className="p-4">
                                {messages.map((message, index) => (
                                    <MessageScrollerItem key={message.id} messageId={message.id}>
                                        <Message
                                            message={message}
                                            reading={reading && index === messages.length - 1}
                                            conversation={conversation.conversation?.id}
                                            conversationsUrl={assistant!.conversationsUrl}
                                            onAnswer={(answers) => {
                                                scrollToEnd();
                                                void session.answer(answers);
                                            }}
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
                                <MessageScrollerItem>{line}</MessageScrollerItem>
                            </MessageScrollerContent>
                        </MessageScrollerViewport>
                    </MessageScroller>
                ) : (
                    <>
                        {!conversation.opening && (
                            <Start
                                onAsk={(text) => {
                                    focusComposer();
                                    void session.send(text);
                                }}
                            />
                        )}
                        <div className="px-4">{line}</div>
                    </>
                )}
            </div>
            <Composer
                ref={composer}
                status={status}
                reading={reading}
                onSend={(text, context) => {
                    scrollToEnd();
                    void session.send(text, context);
                }}
                onStop={() => void session.stop()}
            />
        </div>
    );
}

function Start({ onAsk }: { onAsk: (text: string) => void }) {
    const t = useTranslator();
    const { assistant } = usePanel();
    return (
        <div className="flex flex-col gap-4 overflow-y-auto px-4 py-10">
            {assistant?.description && <p className="text-muted-foreground">{assistant.description}</p>}
            {assistant?.suggestions && assistant.suggestions.length > 0 && (
                <ul className="-mx-2.25 flex flex-col" aria-label={t('assistant.suggestions')}>
                    {assistant.suggestions.map((suggestion) => (
                        <li key={suggestion}>
                            <Button
                                variant="ghost"
                                className="h-auto min-h-8 w-full justify-start py-1.5 text-start whitespace-normal"
                                onClick={() => onAsk(suggestion)}
                            >
                                <ArrowRightIcon
                                    data-icon="inline-start"
                                    aria-hidden="true"
                                    className="rtl:rotate-180"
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
