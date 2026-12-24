import type { MessageStatus } from '@halogenhq/core';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    status: MessageStatus | undefined;
    working: boolean;
    // What the run failed with, from its stream.
    error?: string;
    // The seconds that the run waits for its provider, as on a rate limit.
    waiting?: number;
    // What the last request failed with.
    failure?: { message: string; retryAfter?: number };
    onRetry: () => void;
};

// What the conversation waits for or failed with, under its last message, with Try again. A live region that stays in
// the accessibility tree while it is empty, so that what comes into it is read.
export function StateLine({ status, working, error, waiting, failure, onRetry }: Props) {
    const t = useTranslator();
    const retries = (status === 'failed' || status === 'interrupted') && !working;
    return (
        <div className="flex flex-col items-start gap-2">
            <p
                role="status"
                aria-live="polite"
                className={cn(
                    'text-sm empty:sr-only',
                    failure || (status === 'failed' && !working) ? 'text-destructive' : 'text-muted-foreground',
                )}
            >
                {state(t, status, working, error, failure, waiting)}
            </p>
            {retries && (
                <Button variant="outline" size="sm" onClick={onRetry}>
                    {t('assistant.try_again')}
                </Button>
            )}
        </div>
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
