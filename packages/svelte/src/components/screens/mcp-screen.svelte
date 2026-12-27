<script module lang="ts">
    // How many records the screen's one table counts.
    function totalOf(data: McpScreen['data']): number | undefined {
        const [part, ...others] = Object.values(data);
        if (part?.type !== 'table' || others.length > 0) return undefined;
        return 'total' in part.table.records ? part.table.records.total : undefined;
    }
</script>

<script lang="ts">
    import type { McpScreen } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import { Button } from '@/components/patterns/button';
    import ScreenView from '@/components/screens/screen-view.svelte';
    import {
        Card,
        CardAction,
        CardContent,
        CardDescription,
        CardFooter,
        CardHeader,
        CardTitle,
    } from '@/components/ui/card';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    // A screen in an AI client, whose frame is the card's edge. One of another build shows its title and the way to the
    // panel.
    let { answer, isStale }: { answer: McpScreen; isStale: boolean } = $props();

    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const total = $derived(isStale ? undefined : totalOf(answer.data));
    // The client keeps an old card in its chat, which says when it was true.
    const readAt = $derived(
        formatDate(answer.readAt, { format: 'dateTime', locale: locale.current, timeZone: timeZone.current }),
    );
</script>

<main aria-label={answer.screen.title}>
    <Card size="sm" class="gap-0 rounded-none py-0 ring-0">
        <CardHeader class="px-4 py-2.5">
            <CardTitle><h4>{answer.screen.title}</h4></CardTitle>
            {#if total !== undefined}
                <CardAction class="text-sm text-muted-foreground tabular-nums">{total}</CardAction>
            {/if}
            {#if answer.screen.description}
                <CardDescription>{answer.screen.description}</CardDescription>
            {/if}
        </CardHeader>
        {#if !isStale}
            <CardContent class="min-w-0 px-0"><ScreenView view={answer.screen} place="answer" /></CardContent>
        {/if}
        <CardFooter class="justify-between gap-3 rounded-none bg-transparent px-4 py-2.5">
            {#if readAt}
                <time datetime={readAt.machine} class="min-w-0 text-xs text-muted-foreground">
                    {t('screens.read_at', { time: readAt.text })}
                </time>
            {/if}
            <Button variant="outline" size="sm">
                {#snippet render({ props, state, children })}
                    <a {...props} href={answer.screen.url ?? answer.panel.url}>{@render children?.(state)}</a>
                {/snippet}
                {t('screens.open_in_panel')}
            </Button>
        </CardFooter>
    </Card>
</main>
