import { colorClass, type Tab, type Tabs as TabsComponent } from '@halogenhq/core';
import { useEffect, useRef, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { Icon } from '@/components/icon';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useQueryKey } from '@/hooks/use-query-key';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    component: TabsComponent;
    /**
     * The tabs that show, each with how many of its fields have an error and, for one with a `badgeCount`, how many
     * items its relationship field holds.
     */
    tabs: { tab: Tab; errors: number; count?: number }[];
    /** Renders a tab's components. */
    renderTab: (tab: Tab) => ReactNode;
};

/**
 * Tabs that show one tab's components at a time, listed above them, or beside them when `vertical` from the `md`
 * breakpoint up, where the arrow keys follow the list's orientation. Below `md`, the list is a strip that scrolls
 * sideways. They open the tab that the URL's `tab` names, or else the one the user last opened when they `persistTab`,
 * or else the `activeTab`. A tab shows its badge, or the count of its relationship field's items, and a tab whose
 * fields have errors shows how many, so that a failed save shows where its errors are. Every tab stays mounted, so
 * that its fields still submit, and the tab of the first control that fails the browser's validation opens, so that
 * the browser can show it. Unless they are without a container, the tabs sit in a card.
 */
export function TabsLayout({ component, tabs, renderTab }: Props) {
    const t = useTranslator();
    const keys = tabs.map(({ tab }) => tab.key);
    const [open, setOpen] = useQueryKey('tab', keys, {
        fallback: component.activeTab,
        remember: component.persistTab ? `tabs:${keys.join(',')}` : null,
    });
    const narrow = useIsBelow('md');
    const vertical = !!component.vertical && !narrow;
    const contained = component.contained ?? true;
    const root = useRef<HTMLDivElement>(null);
    const panels = useRef(new Map<string, HTMLElement>());

    useEffect(() => {
        const element = root.current;
        if (!element) return;
        // The browser reports every invalid control in turn, then focuses the first, so only the first one's tab opens.
        // It runs microtasks between the reports, which are one task, so the next task ends the round.
        let reported = false;
        const reveal = (event: Event) => {
            if (reported) return;
            reported = true;
            setTimeout(() => (reported = false));
            const key = [...panels.current].find(([, panel]) => panel.contains(event.target as Node))?.[0];
            if (key !== undefined) flushSync(() => setOpen(key));
        };
        element.addEventListener('invalid', reveal, true);
        return () => element.removeEventListener('invalid', reveal, true);
    }, [setOpen]);

    return (
        <Tabs
            ref={root}
            value={open}
            onValueChange={(value) => value !== null && setOpen(value)}
            orientation={vertical ? 'vertical' : 'horizontal'}
            data-contained={contained || undefined}
            className={cn(contained && 'section-card gap-4 p-section data-vertical:flex-row')}
        >
            {/* The builder takes no label for its tabs, so they are named as Filament names an unlabeled set. The selected
                tab's bar hangs under it, which the scrolling list keeps room for rather than clip. */}
            <TabsList
                variant="line"
                aria-label={t('forms.layouts.tabs')}
                className={
                    vertical
                        ? 'shrink-0'
                        : 'tab-row max-w-full justify-start overflow-x-auto pb-1.5 group-data-horizontal/tabs:h-auto'
                }
            >
                {tabs.map(({ tab, errors, count }) => {
                    const badge = tab.badge ?? (count !== undefined ? String(count) : undefined);
                    return (
                        <TabsTrigger
                            key={tab.key}
                            value={tab.key}
                            // Named "Profile, 1 error", so that the count reads apart from the label.
                            aria-label={
                                errors > 0
                                    ? t('forms.layouts.tab_errors', { label: tab.label, count: errors })
                                    : undefined
                            }
                        >
                            {tab.icon && <Icon name={tab.icon} />}
                            {tab.label}
                            {badge !== undefined && errors === 0 && (
                                <>
                                    {/* Named "Beats 3", apart from the label; the flex layout drops the space. */}{' '}
                                    <span
                                        data-halogen-badge=""
                                        data-halogen-color={tab.badgeColor ?? undefined}
                                        className={cn('status-badge', colorClass(tab.badgeColor ?? 'gray', 'subtle'))}
                                    >
                                        {badge}
                                    </span>
                                </>
                            )}
                            {errors > 0 && (
                                <span
                                    aria-hidden
                                    data-halogen-badge=""
                                    data-halogen-color="danger"
                                    className={cn('status-badge', colorClass('danger', 'subtle'))}
                                >
                                    {errors}
                                </span>
                            )}
                        </TabsTrigger>
                    );
                })}
            </TabsList>
            {tabs.map(({ tab }) => (
                <TabsContent
                    key={tab.key}
                    value={tab.key}
                    keepMounted
                    className="min-w-0"
                    ref={(panel) => {
                        if (!panel) return;
                        panels.current.set(tab.key, panel);
                        return () => void panels.current.delete(tab.key);
                    }}
                >
                    {renderTab(tab)}
                </TabsContent>
            ))}
        </Tabs>
    );
}
