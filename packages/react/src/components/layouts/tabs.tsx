import type { Tab, Tabs as TabsComponent } from '@halogenhq/core';
import { useEffect, useRef, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { Icon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useQueryKey } from '@/hooks/use-query-key';
import { useTranslator } from '@/lib/i18n';

type Props = {
    component: TabsComponent;
    /** The tabs, each with how many of its fields have an error. */
    tabs: { tab: Tab; errors: number }[];
    /** Renders a tab's components. */
    renderTab: (tab: Tab) => ReactNode;
};

/**
 * Tabs that show one tab's components at a time, listed above them, or beside them when `vertical`, and open the tab
 * that the URL's `tab` names. A tab whose fields have errors shows how many, so that a failed save shows where its
 * errors are. Every tab stays mounted, so that its fields still submit, and the tab of the first control that fails
 * the browser's validation opens, so that the browser can show it.
 */
export function TabsLayout({ component, tabs, renderTab }: Props) {
    const t = useTranslator();
    const keys = tabs.map(({ tab }) => tab.key);
    const [open, setOpen] = useQueryKey('tab', keys);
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
            orientation={component.vertical ? 'vertical' : 'horizontal'}
        >
            {/* The builder takes no label for its tabs, so they are named as Filament names an unlabeled set. */}
            <TabsList
                aria-label={t('forms.layouts.tabs')}
                className={component.vertical ? 'shrink-0' : 'max-w-full justify-start overflow-x-auto'}
            >
                {tabs.map(({ tab, errors }) => (
                    <TabsTrigger
                        key={tab.key}
                        value={tab.key}
                        // Named "Profile, 1 error", so that the count reads apart from the label.
                        aria-label={
                            errors > 0 ? t('forms.layouts.tab_errors', { label: tab.label, count: errors }) : undefined
                        }
                    >
                        {tab.icon && <Icon name={tab.icon} />}
                        {tab.label}
                        {errors > 0 && (
                            <Badge variant="destructive" aria-hidden>
                                {errors}
                            </Badge>
                        )}
                    </TabsTrigger>
                ))}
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
