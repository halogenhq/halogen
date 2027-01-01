import { type TableTab } from '@halogenhq/core';
import { cappedCount } from '@halogenhq/core/table';
import { useState } from 'react';
import { Icon } from '@/components/icon';
import { StatusBadge } from '@/components/patterns/status-badge';
import { TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useSelectedTabInView } from '@/hooks/use-selected-tab-in-view';
import { useTranslator } from '@/lib/i18n';

type Props = {
    tabs: TableTab[];
    active: string | undefined;
    // By name, for the tabs that show a badge, once the server counted them, unless the page says them elsewhere.
    counts?: Record<string, number>;
    countLimit?: number | null;
    // What the tabs are of, such as "Posts".
    label: string;
};

export function DataTableTabs({ tabs, active, counts, countLimit, label }: Props) {
    const t = useTranslator();
    const [row, setRow] = useState<HTMLDivElement | null>(null);
    useSelectedTabInView(row, active);
    const badge = (count: number) => {
        const capped = cappedCount(count, countLimit);
        return capped === null ? count : t('table.tabs.capped_count', { count: capped });
    };
    return (
        <TabsList
            ref={setRow}
            variant="line"
            data-halogen-tabs=""
            aria-label={t('table.tabs', { label })}
            className="h-12! max-w-full justify-start gap-4 overflow-x-auto supports-[animation-timeline:scroll()]:scroll-fade-x p-0"
        >
            {tabs.map((tab) => {
                const count = counts?.[tab.name];
                // A status colour marks records that wait, so an empty tab's count stays gray.
                const color = count ? (tab.badgeColor ?? undefined) : undefined;
                return (
                    <TabsTrigger
                        key={tab.name}
                        value={tab.name}
                        data-halogen-tab={tab.name}
                        data-halogen-state={tab.name === active ? 'active' : 'inactive'}
                        className="h-full focus-visible:ring-inset group-data-horizontal/tabs:after:-bottom-px"
                    >
                        {tab.icon && <Icon name={tab.icon} aria-hidden="true" />}
                        {tab.label}
                        {tab.badgeCount && count !== undefined && (
                            <StatusBadge color={color}>{badge(count)}</StatusBadge>
                        )}
                    </TabsTrigger>
                );
            })}
        </TabsList>
    );
}
