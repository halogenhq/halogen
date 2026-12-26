<script lang="ts">
    import type { CustomWidgetProps } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import { StatusBadge, useFormattingLocale, useTimeZone } from '@halogenhq/svelte';
    import { Link } from '@inertiajs/svelte';
    import type { NextMeetupData } from '../../../schemas/next-meetup.schema';
    import PlaceLink from './place-link.svelte';

    let { props }: CustomWidgetProps<NextMeetupData> = $props();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const startsAt = $derived(
        props.startsAt &&
            formatDate(props.startsAt, { format: 'dateTime', locale: locale.current, timeZone: timeZone.current }),
    );
</script>

{#if !props.title}
    <p class="text-sm text-muted-foreground">{props.words.none}</p>
{:else}
    <div class="@container text-sm" data-next-meetup="">
        <div class="grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]">
            <div class="col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center">
                <p class="font-medium">{props.title}</p>
                <StatusBadge color={props.venue ? 'info' : 'gray'}>
                    {props.venue ? props.words.inPerson : props.words.online}
                </StatusBadge>
            </div>
            <dl class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted-foreground">{props.words.when}</dt>
                <dd>
                    {#if startsAt}
                        <time datetime={startsAt.machine} title={startsAt.full}>{startsAt.text}</time>
                    {/if}
                </dd>
            </dl>
            <dl class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted-foreground">{props.words.where}</dt>
                <dd>{props.venue ?? props.words.online}</dd>
            </dl>
            <div class="col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1">
                {#if props.location}
                    <PlaceLink location={props.location} zoom={15} openMap={props.words.openMap} />
                {/if}
                {#if props.calendarUrl}
                    <Link href={props.calendarUrl} class="relative hit-area underline underline-offset-4">
                        {props.words.calendar}
                    </Link>
                {/if}
            </div>
        </div>
    </div>
{/if}
