import { colorClass, type Color } from '@halogenhq/core';
import type { ComponentProps } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** How an action's button is drawn: filled, outlined, or as its text alone (`ghost` and `link`). */
export type ActionAppearance = 'solid' | 'outline' | 'ghost' | 'link';

const VARIANT = { solid: 'default', outline: 'outline', ghost: 'ghost', link: 'link' } as const;
const ROLE = { solid: 'solid', outline: 'outline', ghost: 'text', link: 'text' } as const;

/**
 * An action's button: the primitive button in a schema colour, through the colour map's role for its appearance, and
 * worded in the panel's language while it waits.
 */
export function ActionButton({
    color = 'primary',
    appearance = 'solid',
    className,
    ...props
}: Omit<ComponentProps<typeof Button>, 'color' | 'variant'> & { color?: Color; appearance?: ActionAppearance }) {
    const t = useTranslator();
    return (
        <Button
            variant={VARIANT[appearance]}
            data-halogen-button={appearance}
            data-halogen-color={color}
            pendingAnnouncement={t('controls.pending')}
            className={cn(appearance === 'outline' && controlSurface, colorClass(color, ROLE[appearance]), className)}
            {...props}
        />
    );
}
