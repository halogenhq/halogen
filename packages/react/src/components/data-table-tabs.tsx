import { Icon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useTranslator } from '@/lib/i18n';
import type { TableTab } from '@/types';

type Props = {
    tabs: TableTab[];
    /** The name of the open tab. */
    value: string;
    /** How many records each tab keeps, by name, for the tabs that show a badge, once the server counted them. */
    counts?: Record<string, number>;
    /** What the tabs are of, such as "Posts". */
    label: string;
    onChange: (name: string) => void;
};

/** The list's tabs, each of which keeps the records it matches. Opening one visits the list with its `tab`. */
export function DataTableTabs({ tabs, value, counts, label, onChange }: Props) {
    const t = useTranslator();
    return (
        <Tabs value={value} onValueChange={(next) => next !== null && onChange(next)}>
            <TabsList aria-label={t('table.tabs', { label })} className="max-w-full overflow-x-auto">
                {tabs.map((tab) => (
                    <TabsTrigger key={tab.name} value={tab.name}>
                        {tab.icon && <Icon name={tab.icon} aria-hidden="true" />}
                        {tab.label}
                        {tab.badgeCount && counts?.[tab.name] !== undefined && (
                            <Badge variant="secondary" className="tabular-nums">
                                {counts[tab.name]}
                            </Badge>
                        )}
                    </TabsTrigger>
                ))}
            </TabsList>
        </Tabs>
    );
}
