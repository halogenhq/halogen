import { type ConversationMessageWrite, type MessageStatus } from '@halogenhq/core';
import {
    contextOfferId,
    contextOffers,
    isShared,
    shareContext,
    subscribeToContextOffers,
} from '@halogenhq/core/assistant-context';
import { MESSAGE_LIMIT } from '@halogenhq/core/assistant';
import { ArrowUpIcon, CheckIcon, SquareIcon } from 'lucide-react';
import { useId, useState, useSyncExternalStore, type FormEvent, type KeyboardEvent, type Ref } from 'react';
import { Button } from '@/components/patterns/button';
import { FieldError } from '@/components/ui/field';
import { Textarea } from '@/components/ui/textarea';
import { Toggle } from '@/components/ui/toggle';
import { useTranslator } from '@/lib/i18n';

type Props = {
    ref?: Ref<HTMLTextAreaElement>;
    status: MessageStatus | undefined;
    reading: boolean;
    // What the run failed with, from its stream.
    error?: string;
    // The seconds that the run waits for its provider, as on a rate limit.
    waiting?: number;
    // What the last request failed with.
    failure?: { message: string; retryAfter?: number };
    onSend: (text: string, context: ConversationMessageWrite['context']) => void;
    onStop: () => void;
    onRetry: () => void;
};

// Enter sends, but never while an input method composes a letter, and Shift+Enter breaks the line. Escape gives the
// focus back to the page beside the panel, and over the page closes it. The chips say what goes with the message: the
// page's own reference, on until the user takes it off, and a selection or a form, off until the user turns it on. The
// state line is a live region that stays in the accessibility tree while it is empty, so that what comes into it is read.
export function Composer({ ref, status, reading, error, waiting, failure, onSend, onStop, onRetry }: Props) {
    const t = useTranslator();
    const [text, setText] = useState('');
    const tooLong = useId();
    const offers = useSyncExternalStore(subscribeToContextOffers, contextOffers, contextOffers);
    const working = reading || status === 'running';
    const over = text.length - MESSAGE_LIMIT;
    const canSend = text.trim() !== '' && over <= 0 && !working;

    const send = (event: FormEvent) => {
        event.preventDefault();
        if (!canSend) return;
        const shared = offers.filter(isShared).flatMap((offer) => offer.read() ?? []);
        onSend(text, shared.slice(0, 10) as ConversationMessageWrite['context']);
        setText('');
    };
    const keys = (event: KeyboardEvent<HTMLTextAreaElement>) => {
        if (event.key === 'Enter' && !event.shiftKey && !event.nativeEvent.isComposing) {
            send(event);
        } else if (event.key === 'Escape' && !event.currentTarget.closest('[role="dialog"]')) {
            event.preventDefault();
            document.getElementById('halogen-content')?.focus();
        }
    };

    return (
        <form onSubmit={send} className="flex flex-col gap-2 border-t p-4">
            <p role="status" className="text-xs text-muted-foreground empty:sr-only">
                {state(t, status, working, error, failure, waiting)}
                {(status === 'failed' || status === 'interrupted') && !working && (
                    <Button variant="link" size="sm" onClick={onRetry}>
                        {t('assistant.try_again')}
                    </Button>
                )}
            </p>
            {offers.length > 0 && (
                <div role="group" aria-label={t('assistant.sharing')} className="flex flex-wrap gap-1">
                    {offers.map((offer) => (
                        <Toggle
                            key={contextOfferId(offer)}
                            size="sm"
                            variant="outline"
                            pressed={isShared(offer)}
                            onPressedChange={(pressed) => shareContext(offer, pressed)}
                        >
                            {isShared(offer) && <CheckIcon aria-hidden="true" data-icon="inline-start" />}
                            {offer.label}
                        </Toggle>
                    ))}
                </div>
            )}
            <div className="flex items-end gap-2">
                <Textarea
                    ref={ref}
                    aria-label={t('assistant.composer.label')}
                    placeholder={t('assistant.composer.placeholder')}
                    enterKeyHint="send"
                    value={text}
                    onChange={(event) => setText(event.target.value)}
                    onKeyDown={keys}
                    className="max-h-40 min-h-8 flex-1 resize-none pointer-coarse:min-h-11"
                    aria-invalid={over > 0 || undefined}
                    aria-describedby={over > 0 ? tooLong : undefined}
                />
                {working ? (
                    <Button
                        type="button"
                        size="icon"
                        variant="outline"
                        aria-label={t('assistant.stop')}
                        onClick={onStop}
                    >
                        <SquareIcon aria-hidden="true" />
                    </Button>
                ) : (
                    <Button
                        type="submit"
                        size="icon"
                        // The registry fades a button by its native attribute, which stays off while it keeps the focus.
                        className="data-disabled:opacity-50"
                        aria-label={t('assistant.send')}
                        disabled={!canSend}
                        // Stop turns into Send as the answer ends, and keeps the focus.
                        focusableWhenDisabled
                    >
                        <ArrowUpIcon aria-hidden="true" />
                    </Button>
                )}
            </div>
            {over > 0 && (
                <FieldError id={tooLong} role={undefined}>
                    {t('assistant.too_long', { count: over })}
                </FieldError>
            )}
        </form>
    );
}

function state(
    t: ReturnType<typeof useTranslator>,
    status: MessageStatus | undefined,
    working: boolean,
    error: string | undefined,
    failure: Props['failure'],
    waiting: number | undefined,
): string {
    if (failure) {
        return failure.retryAfter
            ? `${failure.message} ${t('assistant.retry_in', { count: failure.retryAfter })}`
            : failure.message;
    }
    if (typeof navigator !== 'undefined' && !navigator.onLine) return t('assistant.offline');
    if (working && waiting !== undefined) return t('assistant.state.provider_waits', { count: waiting });
    // The thread shows that the run works, at the answer's place.
    if (working) return '';
    switch (status) {
        case 'awaitingApproval':
            return t('assistant.state.waiting');
        case 'stopped':
            return t('assistant.state.stopped');
        case 'failed':
            return error ?? t('assistant.state.failed');
        case 'interrupted':
            return t('assistant.state.interrupted');
        default:
            return '';
    }
}
