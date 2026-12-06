import type { Panel } from '@halogenhq/core';
import { cn } from 'cn';
import { useInitials } from '@/hooks/use-initials';

/** The panel's `brandLogo`, or its `darkModeBrandLogo` in dark mode, named by the brand name. */
export function BrandLogo({ panel, className }: { panel: Panel; className?: string }) {
    const style = { height: panel.brandLogoHeight ?? '1.5rem' };
    const dark = panel.darkModeBrandLogo;

    return (
        <>
            <img
                src={panel.brandLogo ?? undefined}
                alt={panel.brandName}
                style={style}
                className={cn('w-auto', dark && 'dark:hidden', className)}
            />
            {dark && (
                <img
                    src={dark}
                    alt={panel.brandName}
                    style={style}
                    className={cn('hidden w-auto dark:block', className)}
                />
            )}
        </>
    );
}

/**
 * The mark of a panel without a logo: a graphite tile with the initials of its brand name (DS-07), which the name
 * beside it already says, so it is hidden from assistive technology.
 */
export function BrandMonogram({ panel, className }: { panel: Panel; className?: string }) {
    const initials = useInitials();
    return (
        <span
            aria-hidden
            className={cn(
                'grid size-6 shrink-0 place-items-center rounded-lg bg-foreground text-[0.6875rem] font-semibold tracking-[-0.02em] text-card',
                className,
            )}
        >
            {initials(panel.brandName)}
        </span>
    );
}
