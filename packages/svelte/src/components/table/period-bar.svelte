<script lang="ts" generics="View extends CalendarView">
    import type { CalendarView } from '@halogenhq/core';
    import { steppedDate } from '@halogenhq/core/calendar';
    import type { ListParams } from '@halogenhq/core/table';
    import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import { Button } from '@/components/patterns/button';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import { useIsOnCard } from '@/components/table/list-frame';
    import { ButtonGroup } from '@/components/ui/button-group';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // The period that a calendar or a planner shows, the ones beside it and the views.
    let {
        title,
        views,
        view,
        date,
        onVisit,
        onView,
    }: {
        title: string;
        views: View[];
        view: View;
        date: string;
        onVisit: (changes: ListParams) => void;
        onView: (view: View) => void;
    } = $props();

    const t = useTranslator();
    const isOnCard = useIsOnCard();
</script>

<div class={cn('flex flex-wrap items-center gap-x-3 gap-y-2', isOnCard && 'px-4 pb-3')}>
    <p class="me-auto text-base font-medium first-letter:uppercase" aria-live="polite">{title}</p>
    <ButtonGroup>
        <Button
            variant="outline"
            size="icon"
            aria-label={t('table.calendar.previous')}
            onclick={() => onVisit({ date: steppedDate(view, date, -1) })}
        >
            <ChevronLeftIcon class="rtl:rotate-180" aria-hidden="true" />
        </Button>
        <Button variant="outline" onclick={() => onVisit({ date: undefined })}>{t('table.calendar.today')}</Button>
        <Button
            variant="outline"
            size="icon"
            aria-label={t('table.calendar.next')}
            onclick={() => onVisit({ date: steppedDate(view, date, 1) })}
        >
            <ChevronRightIcon class="rtl:rotate-180" aria-hidden="true" />
        </Button>
    </ButtonGroup>
    <Segmented
        class="@max-xl/calendar:w-full"
        aria-label={t('table.calendar.view')}
        bind:value={() => view, (next) => onView(next as View)}
    >
        {#each views as name (name)}
            <Segment class="@max-xl/calendar:flex-1" value={name}>{t(`table.calendar.${name}`)}</Segment>
        {/each}
    </Segmented>
</div>
