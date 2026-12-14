import { colorClass } from '@halogenhq/core';
import { LoaderCircleIcon } from 'lucide-react';
import type { ComponentProps, ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';

type Props = Omit<ComponentProps<typeof Button>, 'children' | 'type' | 'size'> & {
    children: ReactNode;
    pending?: boolean;
};

// A form's submit sits beside its fields, so it takes their height in every density. While `pending` it is disabled but
// keeps focus, as UI SDK's Button asks of a form whose submit handler is async.
export function SubmitButton({ pending = false, disabled, variant, className, children, ...props }: Props) {
    return (
        <Button
            type="submit"
            variant={variant}
            className={cn(
                'h-control',
                (variant ?? 'default') === 'default' && colorClass('primary', 'solid'),
                variant === 'outline' && controlSurface,
                className,
            )}
            disabled={pending || disabled}
            focusableWhenDisabled={pending}
            aria-busy={pending || undefined}
            {...props}
        >
            <PendingLabel pending={pending}>{children}</PendingLabel>
        </Button>
    );
}

// The label stays in place under the spinner, unseen, so the button keeps its width and its accessible name.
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
