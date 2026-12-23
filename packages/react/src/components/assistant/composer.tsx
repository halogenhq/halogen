import { type ConversationMessageWrite, type MessageStatus } from '@halogenhq/core';
import {
    contextOfferId,
    contextOffers,
    isShared,
    shareContext,
    subscribeToContextOffers,
} from '@halogenhq/core/assistant-context';
import { MESSAGE_LIMIT } from '@halogenhq/core/assistant';
import { ArrowUpIcon, CheckIcon, CircleAlertIcon, SquareIcon } from 'lucide-react';
import { useId, useState, useSyncExternalStore, type FormEvent, type KeyboardEvent, type Ref } from 'react';
import { Button } from '@/components/patterns/button';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupTextarea } from '@/components/ui/input-group';
import { Marker, MarkerContent } from '@/components/ui/marker';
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
    const said = state(t, status, working, error, failure, waiting);
    const stopped = (status === 'failed' || status === 'interrupted') && !working;

    return (
        <form onSubmit={send} className="flex flex-col gap-2 p-4 pt-0">
            <div role="status" className="empty:sr-only">
                {failure || stopped ? (
                    // The live region around it reads it, so it is no alert of its own.
                    <Alert role={undefined} variant="destructive">
                        <CircleAlertIcon aria-hidden="true" />
                        <AlertDescription>
                            {said}
                            {stopped && (
                                <Button variant="link" size="sm" onClick={onRetry}>
                                    {t('assistant.try_again')}
                                </Button>
                            )}
                        </AlertDescription>
                    </Alert>
                ) : (
                    said && (
                        <Marker>
                            <MarkerContent>{said}</MarkerContent>
                        </Marker>
                    )
                )}
            </div>
            <InputGroup>
                {offers.length > 0 && (
                    <InputGroupAddon align="block-start" aria-label={t('assistant.sharing')} className="flex-wrap">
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
                    </InputGroupAddon>
                )}
                <InputGroupTextarea
                    ref={ref}
                    aria-label={t('assistant.composer.label')}
                    placeholder={t('assistant.composer.placeholder')}
                    enterKeyHint="send"
                    value={text}
                    onChange={(event) => setText(event.target.value)}
                    onKeyDown={keys}
                    className="max-h-40 min-h-14"
                    aria-invalid={over > 0 || undefined}
                    aria-describedby={over > 0 ? tooLong : undefined}
                />
                <InputGroupAddon align="block-end">
                    {working ? (
                        <InputGroupButton
                            size="icon-sm"
                            variant="outline"
                            className="ms-auto"
                            aria-label={t('assistant.stop')}
                            onClick={onStop}
                        >
                            <SquareIcon aria-hidden="true" />
                        </InputGroupButton>
                    ) : (
                        <InputGroupButton
                            type="submit"
                            size="icon-sm"
                            variant="default"
                            // The registry fades a button by its native attribute, which stays off while it keeps the focus.
                            className="ms-auto data-disabled:opacity-50"
                            aria-label={t('assistant.send')}
                            disabled={!canSend}
                            // Stop turns into Send as the answer ends, and keeps the focus.
                            focusableWhenDisabled
                        >
                            <ArrowUpIcon aria-hidden="true" />
                        </InputGroupButton>
                    )}
                </InputGroupAddon>
            </InputGroup>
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
