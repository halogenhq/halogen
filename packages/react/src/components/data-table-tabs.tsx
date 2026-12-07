import type { TableTab } from '@halogenhq/core';
import { cn } from 'cn';
import type { ReactNode } from 'react';
import { badgeColor } from '@/components/columns/color';
import { Icon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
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
    /** The list of the open tab's records, which is the panel that each tab controls. */
    children: ReactNode;
};

/**
 * The list's tabs, each of which keeps the records it matches, above the list as their panel, a tab's badge in its
 * `badgeColor` when it sets one. Opening one visits the list with its `tab`.
 */
export function DataTableTabs({ tabs, value, counts, label, onChange, children }: Props) {
    const t = useTranslator();
    return (
        <Tabs value={value} onValueChange={(next) => next !== null && onChange(next)} className="gap-4">
            <TabsList aria-label={t('table.tabs', { label })} className="max-w-full overflow-x-auto">
                {tabs.map((tab) => (
                    <TabsTrigger key={tab.name} value={tab.name}>
                        {tab.icon && <Icon name={tab.icon} aria-hidden="true" />}
                        {tab.label}
                        {tab.badgeCount && counts?.[tab.name] !== undefined && (
                            <Badge
                                variant="secondary"
                                className={cn('tabular-nums', tab.badgeColor && badgeColor(tab.badgeColor))}
                            >
                                {counts[tab.name]}
                            </Badge>
                        )}
                    </TabsTrigger>
                ))}
            </TabsList>
            <TabsContent value={value} className="flex min-w-0 flex-col gap-4 text-base">
                {children}
            </TabsContent>
        </Tabs>
    );
}
