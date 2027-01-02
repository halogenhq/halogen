<script lang="ts">
    import type { HomeRecord } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import PanelLink from '@/components/panel-link.svelte';
    import { NavIcon } from '@/components/shell/nav-main';
    import { Card } from '@/components/ui/card';
    import { Item, ItemContent, ItemGroup, ItemMedia } from '@/components/ui/item';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';

    let { records }: { records: HomeRecord[] } = $props();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const since = (date: string) =>
        formatDate(date, { format: 'since', locale: locale.current, timeZone: timeZone.current });
</script>

<Card data-halogen-card="" class="py-0">
    <ItemGroup class="gap-0 divide-y">
        {#each records as record (record.url)}
            {const opened = $derived(since(record.openedAt))}
            <div role="listitem">
                <Item
                    class="flex-nowrap rounded-none border-0 px-4 focus-visible:ring-ring focus-visible:ring-inset pointer-coarse:min-h-11"
                >
                    {#snippet render({ props })}
                        <PanelLink {...props} href={record.url}>
                            <ItemMedia variant="icon" class="text-muted-foreground">
                                <NavIcon link={record} />
                            </ItemMedia>
                            <!-- The resource's name wraps under a title that leaves it no room. -->
                            <ItemContent class="min-w-0 flex-row flex-wrap items-baseline gap-x-2 gap-y-0">
                                <span class="max-w-full truncate font-medium">{record.title}</span>
                                <span class="max-w-full truncate text-muted-foreground">{record.label}</span>
                            </ItemContent>
                            {#if opened}
                                <time
                                    datetime={opened.machine}
                                    title={opened.full}
                                    class="shrink-0 text-muted-foreground"
                                >
                                    {opened.text}
                                </time>
                            {/if}
                        </PanelLink>
                    {/snippet}
                </Item>
            </div>
        {/each}
    </ItemGroup>
</Card>
