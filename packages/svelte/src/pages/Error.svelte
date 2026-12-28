<script module lang="ts">
    import { translator, type ErrorProps, type SharedProps } from '@halogenhq/core';
    import { errorParts, errorTitle, parentItem, type FailedPage } from '@halogenhq/core/error-page';
    import type { LayoutProps } from '@/types';

    type Props = Omit<ErrorProps, keyof SharedProps> & FailedPage;

    export const layout = (props: Props & SharedProps): LayoutProps => {
        const t = translator(props);
        const title = errorTitle(t, props);
        const item = parentItem(props);
        const parts = errorParts(t, props);
        return {
            title,
            description: parts.length === 1 ? parts[0].text : refusal,
            breadcrumbs: item ? [{ title: item.label, href: item.url }, { title }] : [{ title }],
        };
    };
</script>

<script lang="ts">
    import { isMember } from '@halogenhq/core';
    import { waysOn } from '@halogenhq/core/error-page';
    import { usePage } from '@inertiajs/svelte';
    import { Brand } from '@/components/brand-logo';
    import ErrorActions from '@/components/error-actions.svelte';
    import ErrorText from '@/components/error-text.svelte';
    import { Card, CardContent } from '@/components/ui/card';
    import { useTranslator } from '@/lib/i18n';

    // A member sees the page inside the panel's layout, whose header says the message; anyone else on a page of its own.
    let { error, denial, description, requestId, loadFailed }: Props = $props();
    const page = usePage<Partial<SharedProps>>();
    const t = useTranslator();
    const panel = $derived(page.props.panel);
    const failed = $derived({ error, denial, description, requestId, loadFailed });
    const title = $derived(errorTitle(t, failed));
    const member = $derived(isMember(page.props));
    const ways = $derived(waysOn(page.props, t, failed));
</script>

{#snippet refusal()}<ErrorText />{/snippet}

<svelte:head>
    {#if !member}<title>{panel ? `${title} · ${panel.brandName}` : title}</title>{/if}
</svelte:head>

{#if member}
    <ErrorActions {ways} />
{:else}
    <main
        data-halogen-density={panel?.density}
        data-halogen-auth-page=""
        class="flex min-h-svh flex-col items-center justify-center gap-6 bg-background p-5 text-center sm:bg-sidebar sm:p-6"
    >
        {#if panel}<Brand {panel} />{/if}
        <Card
            data-halogen-card=""
            data-halogen-auth-card=""
            class="w-full max-w-md [--card-spacing:0px] max-sm:rounded-none max-sm:bg-transparent max-sm:ring-0 sm:[--card-spacing:--spacing(6)]"
        >
            <CardContent class="flex flex-col items-center gap-5">
                <div class="flex flex-col items-center gap-1">
                    {#if !loadFailed}<p class="text-sm font-medium text-muted-foreground">{error.status}</p>{/if}
                    <h1 class="text-2xl font-semibold tracking-tight">{title}</h1>
                    <p class="mt-1 text-sm text-pretty text-muted-foreground">
                        <ErrorText parts={errorParts(t, failed)} />
                    </p>
                </div>
                <ErrorActions {ways} class="justify-center" />
            </CardContent>
        </Card>
    </main>
{/if}
