<script lang="ts">
    import type { ScreensShowProps, ScreenView as View } from '@halogenhq/core';
    import { Link, router, usePage } from '@inertiajs/svelte';
    import { Button } from '@/components/patterns/button';
    import { useHeldSidePanel } from '@/components/patterns/side-panel';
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
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { toastErrors } from '@/lib/writes';

    // A screen in the conversation, at the conversation's width, which **Open as a page** gives the whole page. Saving names
    // the call, whose screen the server reads, and opens the saved one, behind a panel that lies over the page. While the
    // page beside the panel shows it, opened or saved, the answer keeps its title alone. On the page of a screen that the
    // user saved, **Replace** gives it this one's parts.
    let { view, conversation, toolCall }: { view: View; conversation: string; toolCall: string } = $props();

    const t = useTranslator();
    const panel = usePanel();
    const { hold, release } = useHeldSidePanel();
    const overPage = useIsBelow(() => panel.current.sidebar?.breakpoint ?? 'lg');
    const page = usePage<Partial<ScreensShowProps>>();
    const screensUrl = $derived(panel.current.assistant?.screensUrl);
    const onScreen = $derived(page.component === 'Halogen/Screens/Show');
    const replaces = $derived(onScreen && page.props.saved?.isOwn ? page.props.saved : undefined);
    let phase = $state<'idle' | 'busy' | 'saved' | 'replaced'>('idle');
    let savedUrl = $state<string>();
    const source = $derived({ conversationId: conversation, toolCallId: toolCall });
    const shown = $derived(
        !overPage.current &&
            onScreen &&
            ((page.props.source?.conversationId === conversation && page.props.source.toolCallId === toolCall) ||
                page.url === savedUrl),
    );

    const writing = (done: 'saved' | 'replaced') => ({
        onStart: () => {
            hold();
            phase = 'busy';
        },
        onSuccess: (next: { url: string }) => {
            phase = done;
            if (done === 'saved') savedUrl = next.url;
        },
        onError: toastErrors,
        onFinish: () => {
            release();
            if (phase === 'busy') phase = 'idle';
        },
    });
    const save = (url: string) => router.post(url, { source }, writing('saved'));
    const replace = (url: string) => router.patch(url, { source }, { ...writing('replaced'), preserveScroll: true });
</script>

<section class="p-px" aria-label={view.title}>
    {#if shown}
        <Card size="sm">
            <CardHeader>
                <CardTitle><h4>{view.title}</h4></CardTitle>
            </CardHeader>
        </Card>
    {:else}
        <Card class="gap-0 py-0" size="sm">
            <CardHeader class="px-4 py-2">
                <CardTitle class="self-center"><h4>{view.title}</h4></CardTitle>
                {#if view.url}
                    <CardAction class={cn('-me-1.5 self-center', !view.description && 'row-span-1')}>
                        <Button variant="ghost" size="sm">
                            {#snippet render({ props, state, children })}
                                <Link {...props} href={view.url}>{@render children?.(state)}</Link>
                            {/snippet}
                            {t('assistant.screen.open')}
                        </Button>
                    </CardAction>
                {/if}
                {#if view.description}
                    <CardDescription>{view.description}</CardDescription>
                {/if}
            </CardHeader>
            <CardContent class="min-w-0 px-0"><ScreenView {view} place="answer" /></CardContent>
            {#if screensUrl}
                <CardFooter class="flex-wrap gap-2 px-4">
                    <Button
                        variant="outline"
                        size="sm"
                        disabled={phase !== 'idle'}
                        aria-busy={phase === 'busy' || undefined}
                        onclick={() => save(screensUrl)}
                    >
                        {t(phase === 'saved' ? 'screens.saved' : 'screens.save')}
                    </Button>
                    {#if replaces}
                        <Button
                            variant="outline"
                            size="sm"
                            disabled={phase !== 'idle'}
                            onclick={() => replace(replaces.url)}
                        >
                            {t('screens.replace', { title: replaces.title })}
                        </Button>
                    {/if}
                </CardFooter>
            {/if}
        </Card>
    {/if}
</section>
