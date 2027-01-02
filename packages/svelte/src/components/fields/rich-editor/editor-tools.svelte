<script lang="ts">
    import type { RichEditorToolbarItem } from '@halogenhq/core';
    import { groupKey, isToolGroup, itemKey } from '@halogenhq/core/rich-editor';
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import { Toolbar, ToolbarSeparator } from '@ui-sdk/svelte/toolbar';
    import { SharedTips } from '@/components/patterns/tip';
    import { DropdownMenuGroup, DropdownMenuLabel, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
    import { InputGroupAddon } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import MenuTool from './menu-tool.svelte';
    import ToolbarDropdown from './toolbar-dropdown.svelte';
    import ToolbarMenu from './toolbar-menu.svelte';
    import ToolbarTool from './toolbar-tool.svelte';
    import { useFittingTools } from './use-fitting-tools.svelte';

    // A group that doesn't fit the toolbar's width moves into the overflow menu at its end, with every group after it, and
    // where the first one doesn't, it keeps the tools that do. A `sticky` toolbar stays below the page's sticky layers (`--sticky-offset`) while the editor is in view.
    let { groups, label, sticky }: { groups: RichEditorToolbarItem[][]; label: string; sticky: boolean } = $props();
    const t = useTranslator();
    const fitting = useFittingTools(() => groups.length);
    const hidden = $derived(
        fitting.tools > 0 ? [groups[0].slice(fitting.tools), ...groups.slice(1)] : groups.slice(fitting.visible),
    );

    // A sticky toolbar gives the editor its height, which the content's blocks keep clear of as the browser moves the
    // caret by itself, as an arrow key does (`editor-content`).
    function tellHeight(addon: HTMLElement) {
        const box = addon.parentElement;
        if (!sticky || !box) return;
        const observer = new ResizeObserver(() =>
            box.style.setProperty('--editor-toolbar-height', `${addon.offsetHeight}px`),
        );
        observer.observe(addon);
        return () => {
            observer.disconnect();
            box.style.removeProperty('--editor-toolbar-height');
        };
    }
</script>

<SharedTips>
    <!-- Opaque, since it sticks over the text it scrolls past, on the surface the field shows. -->
    <InputGroupAddon
        {@attach tellHeight}
        align="block-start"
        data-editor-toolbar=""
        class={cn(
            'border-b',
            sticky &&
                'sticky top-(--sticky-offset) z-10 rounded-t-[inherit] bg-card in-data-halogen-modal:bg-popover in-data-halogen-sheet:bg-popover',
        )}
    >
        <Toolbar {@attach fitting.hold} aria-label={label} class="flex min-w-0 flex-1 flex-nowrap items-center">
            {#each groups as group, index (groupKey(group))}
                {const isPart = $derived(index === 0 && fitting.tools > 0)}
                <div
                    data-group={index}
                    data-part={isPart || undefined}
                    hidden={index >= fitting.visible && !isPart}
                    class="flex shrink-0 items-center gap-0.5 pe-0.5"
                >
                    {#if index > 0}<ToolbarSeparator class="me-0.5 w-px self-stretch bg-border" />{/if}
                    {#each isPart ? group.slice(0, fitting.tools) : group as item (itemKey(item))}
                        {#if isToolGroup(item)}<ToolbarDropdown group={item} />{:else}<ToolbarTool tool={item} />{/if}
                    {/each}
                </div>
            {/each}
            {#if hidden.length > 0}
                <div class="flex shrink-0 items-center gap-0.5">
                    {#if fitting.visible > 0}
                        <ToolbarSeparator class="me-0.5 w-px self-stretch bg-border" />
                    {/if}
                    <ToolbarMenu name={t('forms.fields.editor.more')}>
                        {#snippet trigger()}<EllipsisIcon aria-hidden="true" />{/snippet}
                        {#snippet children(opener)}
                            {#each hidden as group, index (groupKey(group))}
                                {#if index > 0}<DropdownMenuSeparator />{/if}
                                {#each group as item (itemKey(item))}
                                    {#if isToolGroup(item)}
                                        <DropdownMenuGroup>
                                            <DropdownMenuLabel>{item.label}</DropdownMenuLabel>
                                            {#each item.tools as tool (tool)}
                                                <MenuTool {tool} textual {opener} />
                                            {/each}
                                        </DropdownMenuGroup>
                                    {:else}
                                        <MenuTool tool={item} textual {opener} />
                                    {/if}
                                {/each}
                            {/each}
                        {/snippet}
                    </ToolbarMenu>
                </div>
            {/if}
        </Toolbar>
    </InputGroupAddon>
</SharedTips>
