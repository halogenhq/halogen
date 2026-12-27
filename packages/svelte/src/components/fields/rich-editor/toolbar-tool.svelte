<script lang="ts">
    import type { RichEditorTool } from '@halogenhq/core';
    import { LINK_PROMPT, RICH_TEXT_TOOLS } from '@halogenhq/core/rich-editor';
    import { ToolbarButton } from '@ui-sdk/svelte/toolbar';
    import ToolButton, { toolClass } from '@/components/fields/tool-button.svelte';
    import { NameTip } from '@/components/patterns/tip';
    import { useTranslator } from '@/lib/i18n';
    import ColorItems from './color-items.svelte';
    import InsertItems from './insert-items.svelte';
    import { TOOL_ICONS } from './tool-icons';
    import ToolbarMenu from './toolbar-menu.svelte';
    import { useTools } from './tools.svelte';

    let { tool }: { tool: RichEditorTool } = $props();
    const t = useTranslator();
    const tools = useTools();
    const definition = $derived(RICH_TEXT_TOOLS[tool]);
    const label = $derived(t(definition.label));
    const state = $derived(tools.states[tool] ?? { active: false, available: true });
    const ToolIcon = $derived(TOOL_ICONS[tool]);

    function run() {
        if (tool === 'attachFiles') tools.attach();
        else definition.run?.(tools.editor);
    }

    const onmousedown = (event: MouseEvent) => event.preventDefault();
</script>

{#snippet icon()}<ToolIcon aria-hidden="true" />{/snippet}

{#if tool === 'textColor'}
    <ToolbarMenu name={label} active={state.active} class="data-active:bg-accent" trigger={icon}>
        <ColorItems />
    </ToolbarMenu>
{:else if tool === 'customBlocks' || tool === 'mergeTags'}
    <ToolbarMenu name={label} trigger={icon}><InsertItems {tool} /></ToolbarMenu>
{:else if tool === 'link'}
    <NameTip name={label} {onmousedown}>
        {#snippet render({ props })}
            <ToolbarButton
                {...props}
                aria-pressed={state.active}
                aria-haspopup="dialog"
                class={toolClass}
                onclick={(event: MouseEvent) => tools.ask(LINK_PROMPT, event.currentTarget as HTMLElement)}
            >
                {@render icon()}
            </ToolbarButton>
        {/snippet}
    </NameTip>
{:else}
    <ToolButton
        {label}
        keys={definition.keys}
        pressed={definition.isActive ? state.active : undefined}
        unavailable={!state.available}
        onRun={run}
    >
        {@render icon()}
    </ToolButton>
{/if}
