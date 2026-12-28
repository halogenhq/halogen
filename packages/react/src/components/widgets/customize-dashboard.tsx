import type { Dashboard } from '@halogenhq/core';
import { customizeDashboard } from '@halogenhq/core/dashboard-layout';
import { CheckIcon, LayoutDashboardIcon } from 'lucide-react';
import { useEffect } from 'react';
import { Button } from '@/components/patterns/button';
import { EmptyState } from '@/components/patterns/empty-state';
import { useIsInActionsBar, useIsPageHeader } from '@/components/patterns/page-header';
import { Suspense } from '@/components/suspense';
import { useIsCustomizing } from '@/hooks/use-customizing';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const LayoutTools = lazyExport(chunks.dashboardLayout, 'LayoutTools');

// One button starts and ends it, so that it keeps the focus. The code of what it shows starts loading as the pointer or
// the focus reaches it.
export function CustomizeDashboard({ dashboard }: { dashboard: Dashboard }) {
    const t = useTranslator();
    const customizing = useIsCustomizing(dashboard.url);
    const size = useIsPageHeader() ? 'lg' : 'default';
    // The bar would hold nothing else on most dashboards, and only what goes on needs to be at hand.
    const isHidden = useIsInActionsBar() && !customizing;
    const load = () => void chunks.dashboardLayout();
    if (isHidden) return null;
    return (
        <div data-customizing={customizing ? '' : undefined} className="flex items-center gap-2 print:hidden">
            {customizing && (
                <Suspense fallback={null}>
                    <LayoutTools dashboard={dashboard} size={size} />
                </Suspense>
            )}
            <Button
                variant={customizing ? 'default' : 'outline'}
                size={size}
                // The icon alone beside a phone's title.
                className="max-sm:aspect-square max-sm:px-0"
                data-customize-dashboard=""
                onPointerEnter={load}
                onFocus={load}
                onClick={() => customizeDashboard(customizing ? undefined : dashboard.url)}
            >
                {customizing ? <CheckIcon aria-hidden="true" /> : <LayoutDashboardIcon aria-hidden="true" />}
                <span className="max-sm:sr-only">{t(customizing ? 'actions.done' : 'widgets.layout.customize')}</span>
            </Button>
        </div>
    );
}

// Where the user has removed every widget.
export function NoWidgets() {
    const t = useTranslator();
    return (
        <EmptyState
            title={t('widgets.layout.empty')}
            description={t('widgets.layout.empty_description')}
            className="rounded-xl border border-dashed"
        />
    );
}

// Ends it as the user leaves the dashboard.
export function useEndCustomizing(url: string | undefined) {
    useEffect(() => () => customizeDashboard(undefined), [url]);
}
