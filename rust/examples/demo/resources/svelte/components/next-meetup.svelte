<script lang="ts">
    import type { CustomWidgetProps } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import { StatusBadge, useFormattingLocale, useTimeZone } from '@halogenhq/svelte';
    import { Link } from '@inertiajs/svelte';
    import type { NextMeetupData } from '../../js/halogen/next-meetup.schema';
    import PlaceLink from './place-link.svelte';

    let { data }: CustomWidgetProps<NextMeetupData> = $props();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const startsAt = $derived(
        data.startsAt &&
            formatDate(data.startsAt, { format: 'dateTime', locale: locale.current, timeZone: timeZone.current }),
    );
</script>

{#if !data.title}
    <p class="text-sm text-muted-foreground">{data.words.none}</p>
{:else}
    <div class="@container text-sm" data-next-meetup="">
        <div class="grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]">
            <div class="col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center">
                <p class="font-medium">{data.title}</p>
                <StatusBadge color={data.venue ? 'info' : 'gray'}>
                    {data.venue ? data.words.inPerson : data.words.online}
                </StatusBadge>
            </div>
            <dl class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted-foreground">{data.words.when}</dt>
                <dd>
                    {#if startsAt}
                        <time datetime={startsAt.machine} title={startsAt.full}>{startsAt.text}</time>
                    {/if}
                </dd>
            </dl>
            <dl class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted-foreground">{data.words.where}</dt>
                <dd>{data.venue ?? data.words.online}</dd>
            </dl>
            <div class="col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1">
                {#if data.location}
                    <PlaceLink location={data.location} zoom={15} openMap={data.words.openMap} />
                {/if}
                {#if data.calendarUrl}
                    <Link href={data.calendarUrl} class="relative hit-area underline underline-offset-4">
                        {data.words.calendar}
                    </Link>
                {/if}
            </div>
        </div>
    </div>
{/if}
