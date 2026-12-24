<script module lang="ts">
    import {
        describeError,
        errorDescription,
        translator,
        type ErrorProps,
        type SharedProps,
        type Translator,
    } from '@halogenhq/core';
    import { parentItem } from '@/lib/error-place';
    import type { LayoutProps } from '@/types';

    type Props = Omit<ErrorProps, keyof SharedProps> & {
        // What the page says in place of its status's message, as for a host's page that doesn't render.
        description?: string;
        // A page whose code failed to load says so in place of its status, and offers to load it again.
        loadFailed?: boolean;
    };

    const titleOf = (t: Translator, { error, loadFailed }: Props) =>
        loadFailed ? t('errors.load_failed') : describeError(t, error.status).title;

    export const layout = (props: Props & SharedProps): LayoutProps => {
        const t = translator(props);
        const title = titleOf(t, props);
        const item = parentItem(props.panel);
        return {
            title,
            description: props.description ?? errorDescription(t, props.error),
            breadcrumbs: item ? [{ title: item.label, href: item.url }, { title }] : [{ title }],
        };
    };
</script>

<script lang="ts">
    import { isMember } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import ErrorActions from '@/components/error-actions.svelte';
    import { useTranslator } from '@/lib/i18n';

    // A member sees the page inside the panel's layout, whose header says the message; anyone else on a page of its own.
    let { error, description, loadFailed }: Props = $props();
    const page = usePage<Partial<SharedProps>>();
    const t = useTranslator();
    const title = $derived(titleOf(t, { error, loadFailed }));
    const member = $derived(isMember(page.props));
</script>

<svelte:head>
    {#if !member}<title>{title}</title>{/if}
</svelte:head>

{#if member}
    <ErrorActions isMember {loadFailed} />
{:else}
    <main
        data-halogen-density={page.props.panel?.density}
        class="flex min-h-svh flex-col items-center justify-center gap-4 bg-background p-4 text-center md:p-6"
    >
        <div class="flex max-w-md flex-col items-center gap-1">
            {#if !loadFailed}<p class="text-sm font-medium text-muted-foreground">{error.status}</p>{/if}
            <h1 class="text-2xl font-semibold tracking-tight">{title}</h1>
            <p class="mt-1 text-sm text-pretty text-muted-foreground">{description ?? errorDescription(t, error)}</p>
        </div>
        <ErrorActions isMember={false} {loadFailed} />
    </main>
{/if}
