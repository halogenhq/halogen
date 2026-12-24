<script lang="ts">
    import { MAX_WIDTHS } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
    import Content from '@/components/content.svelte';
    import { EnvironmentBadge, EnvironmentLine } from '@/components/environment-indicator';
    import ErrorBoundary from '@/components/error-boundary.svelte';
    import PageFailed from '@/components/page-failed.svelte';
    import { RenderHook } from '@/components/render-hook';
    import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
    import { cn } from '@/lib/cn';
    import { usePanel } from '@/lib/panel-context.svelte';
    import type { LayoutProps } from '@/types';

    // The card starts at one height on every page and grows down, so that its title stays from step to step. On a phone
    // it has no edge. Its content spaces what a page draws, a render hook's component included, so a page draws its
    // parts without an element around them.
    let { title, description, children }: LayoutProps & { children: Snippet } = $props();
    const context = usePanel();
    const panel = $derived(context.current);
</script>

<svelte:head><title>{title} · {panel.brandName}</title></svelte:head>

<main
    data-halogen-density={panel.density}
    data-account-page=""
    class="flex min-h-svh flex-col items-center gap-6 bg-background px-5 pt-12 pb-6 sm:bg-sidebar sm:px-6 sm:pt-[13svh]"
>
    <RenderHook hook="headEnd" />
    <div class={cn('flex w-full flex-col items-start gap-6', MAX_WIDTHS[panel.simplePageMaxContentWidth ?? 'sm'])}>
        <div class="flex w-full items-center justify-between gap-2">
            {#if panel.brandLogo}
                <BrandLogo {panel} class="min-w-0 object-contain object-left rtl:object-right" />
            {:else}
                <div class="flex min-w-0 items-center gap-2.5 text-sm font-semibold wrap-anywhere">
                    <BrandMonogram {panel} />
                    {panel.brandName}
                </div>
            {/if}
            <EnvironmentBadge class="shrink-0" />
        </div>
        <Card
            data-halogen-card=""
            data-halogen-auth-card=""
            class="w-full overflow-visible [--card-spacing:0px] max-sm:rounded-none max-sm:bg-transparent max-sm:ring-0 sm:[--card-spacing:--spacing(6)]"
        >
            <CardHeader class="max-sm:mt-4 max-sm:mb-6">
                <CardTitle><h1 class="text-2xl font-semibold tracking-tight">{title}</h1></CardTitle>
                {#if description}<CardDescription><Content of={description} /></CardDescription>{/if}
            </CardHeader>
            <CardContent class="flex flex-col gap-5">
                <ErrorBoundary resetKey={title} {children}>
                    {#snippet fallback(retry)}<PageFailed {retry} />{/snippet}
                </ErrorBoundary>
            </CardContent>
        </Card>
    </div>
    <EnvironmentLine />
    <RenderHook hook="bodyEnd" />
</main>
