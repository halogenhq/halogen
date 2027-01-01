import { colorClass, type TableTab } from '@halogenhq/core';
import { cappedCount } from '@halogenhq/core/table';
import { use } from 'react';
import { Icon } from '@/components/icon';
import { Button } from '@/components/patterns/button';
import { TabCountsContext } from '@/components/table/late-props';
import { Skeleton } from '@/components/ui/skeleton';
import { TabsList, TabsTrigger } from '@/components/ui/tabs';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    tabs: TableTab[];
    active: string | undefined;
    countLimit?: number | null;
    // What the tabs are of, such as "Posts".
    label: string;
    onTab: (name: string) => void;
};

// The tabs' counts in figures, beside the list's chart. Each opens its tab, whose own trigger is on the list's card.
export function TabCounts({ tabs, active, countLimit, label, onTab }: Props) {
    const t = useTranslator();
    return (
        <div role="group" aria-label={t('table.tabs', { label })} className="flex min-w-0 flex-1 @5xl/band:flex-col">
            {tabs.map((tab) => (
                <Button
                    key={tab.name}
                    variant="ghost"
                    aria-current={tab.name === active ? 'true' : undefined}
                    onClick={() => onTab(tab.name)}
                    className="h-14 min-w-0 flex-1 justify-between gap-3 rounded-none border-0 border-e border-border px-4 last:border-e-0 focus-visible:ring-ring focus-visible:ring-inset @5xl/band:h-auto @5xl/band:max-h-24 @5xl/band:w-full @5xl/band:border-e-0 @5xl/band:border-b @5xl/band:last:border-b-0"
                >
                    <TabName tab={tab} />
                    <Count tab={tab} countLimit={countLimit} />
                </Button>
            ))}
        </div>
    );
}

// The same figures as a phone's tabs, in place of a row of them on the list's card.
export function CountedPhoneTabs({ tabs, countLimit, label }: Omit<Props, 'active' | 'onTab'>) {
    const t = useTranslator();
    return (
        <TabsList
            variant="line"
            data-halogen-tabs=""
            aria-label={t('table.tabs', { label })}
            className="grid! h-auto! w-full auto-cols-[minmax(max-content,1fr)] grid-flow-col justify-start gap-0 overflow-x-auto p-0"
        >
            {tabs.map((tab) => (
                <TabsTrigger
                    key={tab.name}
                    value={tab.name}
                    data-halogen-tab={tab.name}
                    className="h-18 w-full min-w-28 flex-col-reverse items-start gap-1 rounded-none border-0 border-e border-e-border px-3 text-xs last:border-e-0 focus-visible:ring-ring focus-visible:ring-inset after:inset-x-0 after:bottom-0 after:h-0.75"
                >
                    <TabName tab={tab} />
                    <Count tab={tab} countLimit={countLimit} />
                </TabsTrigger>
            ))}
        </TabsList>
    );
}

function TabName({ tab }: { tab: TableTab }) {
    return (
        <span className="flex max-w-full min-w-0 items-center gap-1.5">
            {tab.icon && <Icon name={tab.icon} aria-hidden="true" className="size-4 shrink-0 text-muted-foreground" />}
            <span className="truncate">{tab.label}</span>
        </span>
    );
}

// Nothing to count is quiet, and a status colour marks records that wait.
function Count({ tab, countLimit }: { tab: TableTab; countLimit?: number | null }) {
    const t = useTranslator();
    const count = use(TabCountsContext)?.[tab.name];
    if (count === undefined) return <Skeleton aria-hidden="true" className="h-7 w-10" />;
    const capped = cappedCount(count, countLimit);
    return (
        <span
            className={cn(
                'text-2xl/7 tabular-nums @5xl/band:text-[1.75rem]/8',
                count === 0
                    ? 'font-medium text-muted-foreground'
                    : cn('font-semibold tracking-tight', tab.badgeColor && colorClass(tab.badgeColor, 'text')),
            )}
        >
            {capped === null ? count : t('table.tabs.capped_count', { count: capped })}
        </span>
    );
}
