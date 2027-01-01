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
                data-halogen-brand-logo={dark ? 'light' : undefined}
                className={cn('w-auto', dark && 'dark:hidden', className)}
            />
            {dark && (
                <img
                    src={dark}
                    alt={panel.brandName}
                    style={style}
                    data-halogen-brand-logo="dark"
                    className={cn('hidden w-auto dark:block', className)}
                />
            )}
        </>
    );
}

// The panel's logo, or its monogram and name, above a page that has no sidebar.
export function Brand({ panel }: { panel: Panel }) {
    if (panel.brandLogo)
        return <BrandLogo panel={panel} className="min-w-0 object-contain object-left rtl:object-right" />;
    return (
        <div className="flex min-w-0 items-center gap-2.5 text-sm font-semibold wrap-anywhere">
            <BrandMonogram panel={panel} />
            {panel.brandName}
        </div>
    );
}

// Hidden from assistive technology, as the name beside it says what its initials do.
export function BrandMonogram({ panel, className }: { panel: Panel; className?: string }) {
    return (
        <span
            aria-hidden
            className={cn(
                'grid size-6 shrink-0 place-items-center rounded-lg bg-foreground text-xs font-semibold tracking-tight text-card',
                className,
            )}
        >
            {initials(panel.brandName)}
        </span>
    );
}
