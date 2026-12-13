import { LoaderCircleIcon } from 'lucide-react';
import type { ComponentProps, ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';

type Props = Omit<ComponentProps<typeof Button>, 'children' | 'type'> & {
    children: ReactNode;
    /** Whether the form that the button submits is being sent. */
    pending?: boolean;
};

/**
 * A form's submit button. While `pending`, it is disabled but keeps focus, as UI SDK's Button asks of a form whose
 * submit handler is async, is `aria-busy`, and shows its label as `PendingLabel` does.
 */
export function SubmitButton({ pending = false, disabled, children, ...props }: Props) {
    return (
        <Button
            type="submit"
            disabled={pending || disabled}
            focusableWhenDisabled={pending}
            aria-busy={pending || undefined}
            {...props}
        >
            <PendingLabel pending={pending}>{children}</PendingLabel>
        </Button>
    );
}

/**
 * A button's label, with a spinner over it while `pending`. The label stays in place, unseen, so the button keeps its
 * width and its accessible name.
 */
export function PendingLabel({ pending, children }: { pending: boolean; children: ReactNode }) {
    return (
        <>
            {pending && (
                <LoaderCircleIcon
                    aria-hidden="true"
                    className="absolute inset-0 m-auto animate-spin motion-reduce:animate-none"
                />
            )}
            <span className={cn('inline-flex items-center gap-inherit', pending && 'opacity-0')}>{children}</span>
        </>
    );
}
