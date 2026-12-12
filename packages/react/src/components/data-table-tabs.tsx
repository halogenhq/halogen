import { colorClass, type TableTab } from '@halogenhq/core';
import { cappedCount } from '@halogenhq/core/table';
import { Icon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { TabsList, TabsTrigger } from '@/components/ui/tabs';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    tabs: TableTab[];
    /** The name of the tab whose records the list shows. */
    active: string | undefined;
    /** How many records each tab keeps, by name, for the tabs that show a badge, once the server counted them. */
    counts?: Record<string, number>;
    /** The table's `countLimit`, past which a count reads as that many and more. */
    countLimit?: number | null;
    /** What the tabs are of, such as "Posts". */
    label: string;
};

/**
 * The list's tabs, each of which keeps the records it matches, a tab's badge in its `badgeColor` when it sets one, and
 * a count past the table's `countLimit` as the limit and more. They sit in the list's `Tabs`, whose panel holds the
 * records and stays mounted as their code loads.
 */
export function DataTableTabs({ tabs, active, counts, countLimit, label }: Props) {
    const t = useTranslator();
    const badge = (count: number) => {
        const capped = cappedCount(count, countLimit);
        return capped === null ? count : t('table.tabs.capped_count', { count: capped });
    };
    return (
        <TabsList data-halogen-tabs="" aria-label={t('table.tabs', { label })} className="max-w-full overflow-x-auto">
            {tabs.map((tab) => (
                <TabsTrigger
                    key={tab.name}
                    value={tab.name}
                    data-halogen-tab={tab.name}
                    data-halogen-state={tab.name === active ? 'active' : 'inactive'}
                >
                    {tab.icon && <Icon name={tab.icon} aria-hidden="true" />}
                    {tab.label}
                    {tab.badgeCount && counts?.[tab.name] !== undefined && (
                        <Badge
                            variant="secondary"
                            data-halogen-badge=""
                            data-halogen-color={tab.badgeColor ?? undefined}
                            className={cn('tabular-nums', tab.badgeColor && colorClass(tab.badgeColor, 'subtle'))}
                        >
                            {badge(counts[tab.name])}
                        </Badge>
                    )}
                </TabsTrigger>
            ))}
        </TabsList>
    );
}
