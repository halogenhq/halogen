import { type ConversationMessageWrite, type MessageStatus } from '@halogenhq/core';
import {
    contextOfferId,
    contextOffers,
    isShared,
    shareContext,
    subscribeToContextOffers,
    takeQuestions,
} from '@halogenhq/core/assistant-context';
import { MESSAGE_LIMIT } from '@halogenhq/core/assistant';
import { ArrowUpIcon, CheckIcon, SquareIcon } from 'lucide-react';
import { useEffect, useId, useState, useSyncExternalStore, type FormEvent, type KeyboardEvent, type Ref } from 'react';
import { Button } from '@/components/patterns/button';
import { FieldError } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupTextarea } from '@/components/ui/input-group';
import { Toggle } from '@/components/ui/toggle';
import { useTranslator } from '@/lib/i18n';

type Props = {
    ref?: Ref<HTMLTextAreaElement>;
    status: MessageStatus | undefined;
    reading: boolean;
    onSend: (text: string, context: ConversationMessageWrite['context']) => void;
    onStop: () => void;
};

// Enter sends, but never while an input method composes a letter, and Shift+Enter breaks the line. Escape gives the
// focus back to the page beside the panel, and over the page closes it. The chips say what goes with the message: the
// page's own reference, on until the user takes it off, and a selection or a form, off until the user turns it on.
export function Composer({ ref, status, reading, onSend, onStop }: Props) {
    const t = useTranslator();
    const [text, setText] = useState('');
    useEffect(() => takeQuestions(setText), []);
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
            {offers.length > 0 && (
                <div role="group" aria-label={t('assistant.sharing')} className="flex flex-wrap gap-1">
                    {offers.map((offer) => (
                        <Toggle
                            key={contextOfferId(offer)}
                            size="sm"
                            variant={isShared(offer) ? 'default' : 'outline'}
                            pressed={isShared(offer)}
                            onPressedChange={(pressed) => shareContext(offer, pressed)}
                        >
                            {isShared(offer) && <CheckIcon aria-hidden="true" data-icon="inline-start" />}
                            {offer.label}
                        </Toggle>
                    ))}
                </div>
            )}
            <InputGroup>
                <InputGroupTextarea
                    ref={ref}
                    aria-label={t('assistant.composer.label')}
                    placeholder={t('assistant.composer.placeholder')}
                    enterKeyHint="send"
                    rows={1}
                    value={text}
                    onChange={(event) => setText(event.target.value)}
                    onKeyDown={keys}
                    className="max-h-40 min-h-11 py-3 pointer-coarse:min-h-14 pointer-coarse:py-4"
                    aria-invalid={over > 0 || undefined}
                    aria-describedby={over > 0 ? tooLong : undefined}
                />
                <InputGroupAddon align="inline-end" className="self-end pe-1.5 has-[>button]:me-0">
                    {working ? (
                        <Button size="icon" variant="outline" aria-label={t('assistant.stop')} onClick={onStop}>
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
