import { cn } from 'cn';
import type { Panel } from '@/types';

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
