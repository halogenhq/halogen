import type { VariantProps } from 'class-variance-authority';
import type { ComponentProps, ReactNode } from 'react';
import { Spinner } from '@/components/patterns/spinner';
import { Button as RegistryButton, buttonVariants } from '@/components/ui/button';
import { cn } from '@/lib/cn';

export { buttonVariants };

type Variants = VariantProps<typeof buttonVariants>;
export type ButtonVariant = NonNullable<Variants['variant']>;
export type ButtonSize = NonNullable<Variants['size']>;

export type ButtonProps = Omit<ComponentProps<typeof RegistryButton>, 'children'> & {
    // Whether what the button started still runs. It is disabled then, and keeps its focus, its width and its name.
    pending?: boolean;
    children?: ReactNode;
};

// The registry fills an open ghost trigger, as a menu's. A disclosure's toggle, which opens in place and most often starts
// open, would read as pressed.
const DISCLOSURE = 'not-hover:not-[[aria-haspopup]]:aria-expanded:bg-transparent';

// The registry fades `:disabled` alone, which a button that keeps its focus isn't. A pending one shows its spinner.
const DISABLED = 'data-disabled:cursor-not-allowed data-disabled:opacity-50';

// The registry's button with a pending state. A link takes the primary that reads as text, which a panel's own light
// primary isn't, and `data-size` is what a coarse pointer sizes it by (core's `controls.css`). The registry's
// `transition-all` would animate the `visibility` that a toolbar hides it by.
export function Button({ variant, size = 'default', pending, disabled, className, children, ...props }: ButtonProps) {
    return (
        <RegistryButton
            variant={variant}
            size={size}
            data-size={size}
            className={cn(
                'transition',
                variant === 'link' && 'text-primary-text',
                variant === 'ghost' && DISCLOSURE,
                !pending && DISABLED,
                className,
            )}
            disabled={pending || disabled}
            focusableWhenDisabled={pending}
            aria-busy={pending || undefined}
            {...props}
        >
            {pending === undefined ? children : <PendingLabel pending={pending}>{children}</PendingLabel>}
        </RegistryButton>
    );
}

// The label stays in place under the spinner, unseen, so the button keeps its width and its accessible name.
export function PendingLabel({ pending, children }: { pending: boolean; children: ReactNode }) {
    return (
        <>
            {pending && <Spinner className="absolute inset-0 m-auto" />}
            <span className={cn('inline-flex items-center gap-[inherit]', pending && 'opacity-0')}>{children}</span>
        </>
    );
}
