import { colorClass, type TableTab } from '@halogenhq/core';
import { cn } from 'cn';
import { Icon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useTranslator } from '@/lib/i18n';

type Props = {
    tabs: TableTab[];
    /** The name of the open tab. */
    value: string;
    /** How many records each tab keeps, by name, for the tabs that show a badge, once the server counted them. */
    counts?: Record<string, number>;
    /** What the tabs are of, such as "Posts". */
    label: string;
    onChange: (name: string) => void;
    /** The id of each tab, by name, which labels the panel while it is open. */
    tabId: (name: string) => string;
    /**
     * The id of the list of the open tab's records, the panel that the open tab controls, which the table renders beside
     * the tabs rather than in them, so that the list stays mounted as their code loads.
     */
    panelId: string;
};

/**
 * The list's tabs, each of which keeps the records it matches, above the list as their panel, a tab's badge in its
 * `badgeColor` when it sets one. Opening one visits the list with its `tab`.
 */
export function DataTableTabs({ tabs, value, counts, label, onChange, tabId, panelId }: Props) {
    const t = useTranslator();
    return (
        <Tabs value={value} onValueChange={(next) => next !== null && onChange(next)}>
            <TabsList aria-label={t('table.tabs', { label })} className="max-w-full overflow-x-auto">
                {tabs.map((tab) => (
                    <TabsTrigger
                        key={tab.name}
                        value={tab.name}
                        id={tabId(tab.name)}
                        aria-controls={tab.name === value ? panelId : undefined}
                    >
                        {tab.icon && <Icon name={tab.icon} aria-hidden="true" />}
                        {tab.label}
                        {tab.badgeCount && counts?.[tab.name] !== undefined && (
                            <Badge
                                variant="secondary"
                                className={cn('tabular-nums', tab.badgeColor && colorClass(tab.badgeColor, 'subtle'))}
                            >
                                {counts[tab.name]}
                            </Badge>
                        )}
                    </TabsTrigger>
                ))}
            </TabsList>
        </Tabs>
    );
}
