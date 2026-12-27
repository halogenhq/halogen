<script module lang="ts">
    // A cell of the dropdown's grid, which shows its tool's icon alone.
    const CELL =
        "flex size-8 cursor-default items-center justify-center rounded-md outline-hidden select-none data-checked:bg-muted data-checked:text-foreground data-disabled:pointer-events-none data-disabled:opacity-50 data-[highlighted]:bg-muted [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";
</script>

<script lang="ts">
    import type { RichEditorTool } from '@halogenhq/core';
    import { LINK_PROMPT, RICH_TEXT_TOOLS } from '@halogenhq/core/rich-editor';
    import { MenuCheckboxItem } from '@ui-sdk/svelte/menu';
    import { NameTip } from '@/components/patterns/tip';
    import { DropdownMenuCheckboxItem, DropdownMenuItem } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import ColorItems from './color-items.svelte';
    import InsertItems from './insert-items.svelte';
    import { TOOL_ICONS } from './tool-icons';
    import { useTools } from './tools.svelte';

    // With its label beside its icon when `textual`, or else as an icon named for assistive technology and on hover.
    let {
        tool,
        textual,
        opener,
    }: {
        tool: RichEditorTool;
        textual: boolean;
        // Where the link's popover opens.
        opener: () => HTMLElement | null;
    } = $props();
    const t = useTranslator();
    const tools = useTools();
    const definition = $derived(RICH_TEXT_TOOLS[tool]);
    const label = $derived(t(definition.label));
    const state = $derived(tools.states[tool] ?? { active: false, available: true });
    const isToggle = $derived(!!definition.isActive && tool !== 'link');
    const ToolIcon = $derived(TOOL_ICONS[tool]);

    function select() {
        if (tool === 'attachFiles') return tools.attach();
        if (tool !== 'link') return definition.run?.(tools.editor);
        const anchor = opener();
        if (anchor) tools.ask(LINK_PROMPT, anchor);
    }
</script>

{#if tool === 'textColor'}
    <ColorItems />
{:else if tool === 'customBlocks' || tool === 'mergeTags'}
    <InsertItems {tool} />
{:else if textual && isToggle}
    <DropdownMenuCheckboxItem
        value={tool}
        bind:checked={() => state.active, select}
        disabled={!state.available}
        closeOnSelect
    >
        <ToolIcon aria-hidden="true" />{label}
    </DropdownMenuCheckboxItem>
{:else if textual}
    <DropdownMenuItem disabled={!state.available} onSelect={select}>
        <ToolIcon aria-hidden="true" />{label}
    </DropdownMenuItem>
{:else}
    <NameTip name={label} keys={definition.keys}>
        {#snippet render({ props })}
            {#if isToggle}
                <MenuCheckboxItem
                    {...props}
                    value={tool}
                    bind:checked={() => state.active, select}
                    disabled={!state.available}
                    closeOnSelect
                    class={CELL}
                >
                    <ToolIcon aria-hidden="true" />
                </MenuCheckboxItem>
            {:else}
                <DropdownMenuItem {...props} disabled={!state.available} class={CELL} onSelect={select}>
                    <ToolIcon aria-hidden="true" />
                </DropdownMenuItem>
            {/if}
        {/snippet}
    </NameTip>
{/if}
