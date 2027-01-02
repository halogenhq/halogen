<script lang="ts">
    import { colorClass, isPanelUrl, isSafeUrl, type Action } from '@halogenhq/core';
    import { Link, router } from '@inertiajs/svelte';
    import type { ComponentProps, Snippet } from 'svelte';
    import Icon from '@/components/icon.svelte';
    import { Button } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';
    import { toastErrors } from '@/lib/writes';

    // The actions alone, which the caller lays out in its own row, beside a toast's own button. The renderer leaves out
    // an action whose URL could run script, as the server refuses it. An action's URL into the panel is an Inertia visit,
    // any other a plain link, which opens after `onAction` unless it prevents the click's default. A run passes `run`,
    // which the callback calls once its own request is done, since the run's visit would cancel a visit still on its way.
    let {
        actions,
        panelPath,
        onAction,
        onFailure,
        onClose,
    }: {
        actions: Action[];
        panelPath?: string;
        onAction?: (action: Action, event: MouseEvent, run?: () => void) => void;
        // The server failed the action's run and says that it may be tried again.
        onFailure?: (action: Action) => void;
        onClose?: () => void;
    } = $props();

    const viewOf = (action: Action) => action.view ?? 'link';

    const classOf = (action: Action) => {
        const view = viewOf(action);
        return cn(
            // A link keeps the row's height, reaches the target size beyond its box, and takes the primary that reads as
            // text.
            view === 'link' && 'px-0',
            view === 'link' && 'text-primary-text',
            action.color &&
                colorClass(action.color, view !== 'button' ? 'text' : action.outlined ? 'outline' : 'solid'),
        );
    };

    const variantOf = (action: Action) => {
        if (viewOf(action) === 'iconButton') return 'ghost';
        if (viewOf(action) === 'link') return 'link';
        return action.color && !action.outlined ? 'default' : 'outline';
    };

    // The record action's own endpoint authorizes and throttles the run as its button on the record would, and the page
    // shows its toast. The notification stays unless it says to close.
    function run(action: Action, runUrl: string, event: MouseEvent) {
        const send = () =>
            router.post(
                runUrl,
                {},
                {
                    preserveScroll: true,
                    onError: toastErrors,
                    onHttpException: ({ headers }) => {
                        if (headers['halogen-undo'] === 'kept') onFailure?.(action);
                    },
                },
            );
        if (action.close) onClose?.();
        if (onAction) onAction(action, event, send);
        else send();
    }

    function pick(action: Action, event: MouseEvent) {
        if (action.runUrl) return run(action, action.runUrl, event);
        onAction?.(action, event);
        onClose?.();
    }

    type Part = Parameters<NonNullable<ComponentProps<typeof Button>['render']>>[0];
</script>

{#each actions.filter((action) => !action.url || isSafeUrl(action.url)) as action (action.name)}
    {const isIcon = $derived(viewOf(action) === 'iconButton')}
    {#snippet link({ props, state, children }: Part)}
        {#snippet content()}{@render (children as Snippet<[unknown]> | undefined)?.(state)}{/snippet}
        {#if !action.openUrlInNewTab && panelPath !== undefined && isPanelUrl(action.url!, panelPath)}
            <Link {...props} href={action.url!}>{@render content()}</Link>
        {:else}
            <a
                {...props}
                href={action.url}
                target={action.openUrlInNewTab ? '_blank' : undefined}
                rel={action.openUrlInNewTab ? 'noopener noreferrer' : undefined}
            >
                {@render content()}
            </a>
        {/if}
    {/snippet}
    <Button
        variant={variantOf(action)}
        size={isIcon ? 'icon-sm' : 'sm'}
        data-size={isIcon ? 'icon-sm' : 'sm'}
        class={classOf(action)}
        aria-label={isIcon ? action.label : undefined}
        title={action.tooltip ?? (isIcon ? action.label : undefined)}
        onclick={(event: MouseEvent) => pick(action, event)}
        render={!action.runUrl && action.url ? link : undefined}
    >
        {#if action.icon}<Icon name={action.icon} />{/if}
        {#if !isIcon}{action.label}{/if}
    </Button>
{/each}
