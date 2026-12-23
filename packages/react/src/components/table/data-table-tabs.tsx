import { colorClass, type TableTab } from '@halogenhq/core';
import { cappedCount } from '@halogenhq/core/table';
import { useState } from 'react';
import { Icon } from '@/components/icon';
import { TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useSelectedTabInView } from '@/hooks/use-selected-tab-in-view';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    tabs: TableTab[];
    active: string | undefined;
    // By name, for the tabs that show a badge, once the server counted them.
    counts?: Record<string, number>;
    countLimit?: number | null;
    // What the tabs are of, such as "Posts".
    label: string;
};

// The padding keeps the selected tab's bar, 5 px under the tab, inside the scrolling list; h-9 keeps the tab 26 px.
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
            className="tab-row max-w-full justify-start overflow-x-auto pb-1.5 group-data-horizontal/tabs:h-9"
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
                    >
                        {tab.icon && <Icon name={tab.icon} aria-hidden="true" />}
                        {tab.label}
                        {tab.badgeCount && count !== undefined && (
                            <span
                                data-halogen-badge=""
                                data-halogen-color={color}
                                className={cn('status-badge', colorClass(color ?? 'gray', 'subtle'))}
                            >
                                {badge(count)}
                            </span>
                        )}
                    </TabsTrigger>
                );
            })}
        </TabsList>
    );
}
