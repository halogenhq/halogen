import { colorClass } from '@halogenhq/core';
import { LoaderCircleIcon } from 'lucide-react';
import type { ComponentProps, ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';

type Props = Omit<ComponentProps<typeof Button>, 'children' | 'type'> & {
    children: ReactNode;
    // While the form is sent, the button is disabled but keeps focus, as UI SDK's Button asks of an async submit.
    pending?: boolean;
};

export function SubmitButton({ pending = false, disabled, variant, className, children, ...props }: Props) {
    return (
        <Button
            type="submit"
            variant={variant}
            className={cn((variant ?? 'default') === 'default' && colorClass('primary', 'solid'), className)}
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
