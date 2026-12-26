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
    import ErrorActions from '@/components/error-actions.svelte';
    import ErrorText from '@/components/error-text.svelte';
    import { useTranslator } from '@/lib/i18n';

    // A member sees the page inside the panel's layout, whose header says the message; anyone else on a page of its own.
    let { error, denial, description, loadFailed }: Props = $props();
    const page = usePage<Partial<SharedProps>>();
    const t = useTranslator();
    const failed = $derived({ error, denial, description, loadFailed });
    const title = $derived(errorTitle(t, failed));
    const member = $derived(isMember(page.props));
    const ways = $derived(waysOn(page.props, t, failed));
</script>

{#snippet refusal()}<ErrorText />{/snippet}

<svelte:head>
    {#if !member}<title>{title}</title>{/if}
</svelte:head>

{#if member}
    <ErrorActions {ways} />
{:else}
    <main
        data-halogen-density={page.props.panel?.density}
        class="flex min-h-svh flex-col items-center justify-center gap-4 bg-background p-4 text-center md:p-6"
    >
        <div class="flex max-w-md flex-col items-center gap-1">
            {#if !loadFailed}<p class="text-sm font-medium text-muted-foreground">{error.status}</p>{/if}
            <h1 class="text-2xl font-semibold tracking-tight">{title}</h1>
            <p class="mt-1 text-sm text-pretty text-muted-foreground"><ErrorText parts={errorParts(t, failed)} /></p>
        </div>
        <ErrorActions {ways} class="justify-center" />
    </main>
{/if}
