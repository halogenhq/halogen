<script lang="ts">
    import { useShortcutHint } from '@ui-sdk/svelte/shortcuts';
    import { getContext, type ComponentProps } from 'svelte';
    import { Kbd } from '@/components/ui/kbd';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { SHARED_TIPS, type SharedTipControllers } from './context';

    type Trigger = ComponentProps<typeof TooltipTrigger>;

    // Shows the name of a control that is an icon alone, with its shortcut. The `render` snippet draws the control.
    let {
        name,
        keys,
        render,
        container,
        ...trigger
    }: {
        name: string;
        // The shortcut that does the same, in UI SDK's syntax.
        keys?: string;
        render: NonNullable<Trigger['render']>;
        container?: HTMLElement;
    } & Omit<Trigger, 'controller' | 'payload' | 'render' | 'name'> = $props();
    const shared = getContext<SharedTipControllers | undefined>(SHARED_TIPS);
    const hint = useShortcutHint(() => keys ?? '');
</script>

{#snippet said()}
    {name}{#if keys}<Kbd>{hint.text}</Kbd>{/if}
{/snippet}

<!-- The name is the control's own, so the tooltip doesn't say it again. -->
{#snippet named({ props, state, children }: Parameters<typeof render>[0])}
    {@render render({
        props: { ...props, 'aria-describedby': undefined, 'aria-labelledby': undefined },
        state,
        children,
    })}
{/snippet}

{#snippet control()}
    <TooltipTrigger
        controller={shared?.tip}
        payload={shared ? said : undefined}
        aria-label={name}
        aria-keyshortcuts={keys ? hint.ariaKeyshortcuts : undefined}
        {...trigger}
        render={named}
    />
{/snippet}

{#if shared}
    {@render control()}
{:else}
    <Tooltip type="label">
        {@render control()}
        <TooltipContent {container}>{@render said()}</TooltipContent>
    </Tooltip>
{/if}
