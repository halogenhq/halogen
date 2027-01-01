<script lang="ts">
    import type { ListLayout, Table } from '@halogenhq/core';
    import CalendarDaysIcon from '@lucide/svelte/icons/calendar-days';
    import ChartNoAxesGanttIcon from '@lucide/svelte/icons/chart-no-axes-gantt';
    import KanbanIcon from '@lucide/svelte/icons/kanban';
    import Rows3Icon from '@lucide/svelte/icons/rows-3';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import { NameTip } from '@/components/patterns/tip';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    const ROWS = 'rows';

    let {
        table,
        compact = false,
        layout,
        onLayout,
    }: {
        table: Pick<Table, 'board' | 'calendar' | 'planner'>;
        // None for the rows.
        layout?: ListLayout;
        // A toolbar's switch shows the icons alone, whose tooltips name them.
        compact?: boolean;
        onLayout: (layout: ListLayout | undefined) => void;
    } = $props();

    const t = useTranslator();
    const label = $props.id();
    const choices = $derived(
        [
            { value: ROWS, label: t('table.list_layout.rows'), icon: Rows3Icon, isOffered: true },
            { value: 'board', label: t('table.list_layout.board'), icon: KanbanIcon, isOffered: !!table.board },
            {
                value: 'calendar',
                label: t('table.list_layout.calendar'),
                icon: CalendarDaysIcon,
                isOffered: !!table.calendar,
            },
            {
                value: 'planner',
                label: t('table.list_layout.planner'),
                icon: ChartNoAxesGanttIcon,
                isOffered: !!table.planner,
            },
        ].filter((choice) => choice.isOffered),
    );
</script>

<div class="flex flex-col gap-2">
    <span class={cn('text-sm font-medium', compact && 'sr-only')} id={label}>{t('table.list_layout.label')}</span>
    <Segmented
        class={cn(!compact && 'w-full')}
        aria-labelledby={label}
        bind:value={() => layout ?? ROWS, (next) => onLayout(next === ROWS ? undefined : (next as ListLayout))}
    >
        {#each choices as choice (choice.value)}
            {#if compact}
                <NameTip name={choice.label}>
                    {#snippet render({ props })}
                        <Segment class="w-8" value={choice.value} {...props}>
                            <choice.icon aria-hidden="true" />
                        </Segment>
                    {/snippet}
                </NameTip>
            {:else}
                <Segment class="flex-1" value={choice.value}>
                    <choice.icon aria-hidden="true" />
                    {choice.label}
                </Segment>
            {/if}
        {/each}
    </Segmented>
</div>
