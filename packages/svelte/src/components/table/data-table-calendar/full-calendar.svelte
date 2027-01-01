<script module lang="ts">
    import type { DayCellInfo, DayHeaderInfo, EventDisplayInfo, ListDayHeaderInnerInfo } from 'fullcalendar';
    import type { Snippet } from 'svelte';

    type Drawn = {
        dayHeaderContent: DayHeaderInfo;
        dayCellTopContent: DayCellInfo;
        listDayHeaderContent: ListDayHeaderInnerInfo;
        eventContent: EventDisplayInfo;
    };
    export type CalendarContent = { [Name in keyof Drawn]: Snippet<[Drawn[Name]]> };
</script>

<script lang="ts">
    import { Calendar, type CalendarOptions, type CustomRenderingHandler } from 'fullcalendar';
    import { untrack } from 'svelte';
    import { SvelteMap } from 'svelte/reactivity';
    import Portal from '@/components/portal.svelte';

    // FullCalendar's own class, whose content the snippets draw as its framework packages do: it names the element of
    // each, and says when one goes.
    let { options, ...content }: { options: CalendarOptions } & CalendarContent = $props();
    type Rendering = Parameters<CustomRenderingHandler<unknown>>[0];
    const renderings = new SvelteMap<string, Rendering>();
    const given = $derived<CalendarOptions>({
        ...options,
        customRenderingMetaMap: content,
        handleCustomRendering: (rendering: Rendering) =>
            untrack(() => {
                if (rendering.isActive) renderings.set(rendering.id, rendering);
                else renderings.delete(rendering.id);
            }),
    });

    function draw(element: HTMLElement) {
        const calendar = new Calendar(
            element,
            untrack(() => given),
        );
        untrack(() => calendar.render());
        $effect(() => {
            const next = given;
            untrack(() => calendar.resetOptions(next));
        });
        return () => calendar.destroy();
    }
</script>

<div {@attach draw}></div>
{#each renderings as [id, { containerEl, generatorMeta, renderProps }] (id)}
    <Portal to={containerEl}>{@render (generatorMeta as Snippet<[unknown]>)(renderProps)}</Portal>
{/each}
