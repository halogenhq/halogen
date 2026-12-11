import { colorClass, type TableTab } from '@halogenhq/core';
import { cn } from 'cn';
import { Icon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useTranslator } from '@/lib/i18n';

type Props = {
    tabs: TableTab[];
    /** The name of the tab whose records the list shows. */
    active: string | undefined;
    /** How many records each tab keeps, by name, for the tabs that show a badge, once the server counted them. */
    counts?: Record<string, number>;
    /** What the tabs are of, such as "Posts". */
    label: string;
};

/**
 * The list's tabs, each of which keeps the records it matches, a tab's badge in its `badgeColor` when it sets one. They
 * sit in the list's `Tabs`, whose panel holds the records and stays mounted as their code loads.
 */
export function DataTableTabs({ tabs, active, counts, label }: Props) {
    const t = useTranslator();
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
                            {counts[tab.name]}
                        </Badge>
                    )}
                </TabsTrigger>
            ))}
        </TabsList>
    );
}
