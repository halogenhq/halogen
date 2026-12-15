import { type Panel, initials } from '@halogenhq/core';
import { cn } from '@/lib/cn';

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

// Hidden from assistive technology, as the name beside it says what its initials do.
export function BrandMonogram({ panel, className }: { panel: Panel; className?: string }) {
    return (
        <span
            aria-hidden
            className={cn(
                'grid size-6 shrink-0 place-items-center rounded-lg bg-foreground text-small font-semibold tracking-tight text-card',
                className,
            )}
        >
            {initials(panel.brandName)}
        </span>
    );
}
