import { colorClass } from '@halogenhq/core';
import type { ComponentProps, ReactNode } from 'react';
import { Spinner } from '@/components/patterns/spinner';
import { Button as RegistryButton } from '@/components/ui/button';
import { cn } from '@/lib/cn';

export type ButtonVariant = 'primary' | 'outline' | 'ghost' | 'danger' | 'link';
export type ButtonSize = 'xs' | 'sm' | 'md' | 'lg';

export type ButtonProps = Omit<ComponentProps<typeof RegistryButton>, 'variant' | 'size' | 'children'> & {
    variant?: ButtonVariant;
    size?: ButtonSize;
    // Whether the button is a square around its icon, which `aria-label` names.
    iconOnly?: boolean;
    // Whether a danger button only opens the step that destroys, so it takes the tint and leaves the solid to that step.
    tinted?: boolean;
    // Whether what the button started still runs. It is disabled then, and keeps its focus, its width and its name.
    pending?: boolean;
    children?: ReactNode;
};

const GHOST = 'hover:bg-accent aria-expanded:bg-accent dark:hover:bg-accent';

// It takes the field's surface, over the registry's page grey and grey slab, and the foreground for its label, which the
// registry leaves to the text around it. It acts and holds no value, so dark mode draws its hairline as light mode does,
// where the registry gives it a field's edge.
const OUTLINE = `bg-card text-foreground dark:border-border dark:bg-transparent dark:focus-visible:border-ring dark:aria-expanded:bg-accent ${GHOST}`;

const VARIANTS = {
    primary: { registry: 'default', className: colorClass('primary', 'solid') },
    outline: { registry: 'outline', className: OUTLINE },
    ghost: { registry: 'ghost', className: GHOST },
    danger: { registry: 'default', className: colorClass('danger', 'solid') },
    link: { registry: 'link', className: 'link-underline h-auto p-0 text-primary-text' },
} as const;

const TINTED = { registry: 'destructive', className: undefined } as const;

// The density's token beside the registry's size wins in the stylesheet, so a button follows the density and a coarse
// pointer as the controls beside it do. The smallest has no token: its hit area reaches the pointer's target.
const SIZES = {
    xs: { label: 'xs', icon: 'icon-xs', height: undefined, square: undefined },
    sm: { label: 'sm', icon: 'icon-sm', height: 'h-control-sm text-sm', square: 'size-control-sm' },
    md: { label: 'default', icon: 'icon', height: 'h-control', square: 'size-control' },
    lg: { label: 'lg', icon: 'icon-lg', height: 'h-control-lg', square: 'size-control-lg' },
} as const;

// Every button of the panel: its height, surface, hover, text size and pending state in one place, over the registry's.
export function Button({
    variant = 'primary',
    size = 'md',
    iconOnly = false,
    tinted = false,
    pending,
    disabled,
    className,
    children,
    ...props
}: ButtonProps) {
    const look = variant === 'danger' && tinted ? TINTED : VARIANTS[variant];
    const box = SIZES[size];
    // A small ghost button sits inside a bar, a heading or a card, whose room it keeps on a coarse pointer too: its hit
    // area reaches the target. One in a row of controls sets `h-control-sm`.
    const height = variant === 'ghost' && size === 'sm' ? 'text-sm' : iconOnly ? box.square : box.height;
    return (
        <RegistryButton
            variant={look.registry}
            size={iconOnly ? box.icon : box.label}
            className={cn(height, look.className, className)}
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
            <span className={cn('inline-flex items-center gap-inherit', pending && 'opacity-0')}>{children}</span>
        </>
    );
}
