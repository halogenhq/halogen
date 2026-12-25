<script lang="ts">
    import type { Builder, BuilderBlock } from '@halogenhq/core';
    import { blockGroups } from '@halogenhq/core/list-fields';
    import type { Snippet } from 'svelte';
    import Icon from '@/components/icon.svelte';
    import {
        Command,
        CommandEmpty,
        CommandGroup,
        CommandInput,
        CommandItem,
        CommandList,
    } from '@/components/ui/command';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuLabel,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { useTranslator } from '@/lib/i18n';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';

    // The trigger adds the builder's only type, or opens the types. One that the list holds its `maxItems` of shows, but
    // can't be picked.
    let {
        component,
        offered,
        onPick,
        trigger,
    }: {
        component: Builder;
        offered: (block: BuilderBlock) => boolean;
        onPick: (block: BuilderBlock) => void;
        trigger: Snippet<[props: Record<string, any>]>;
    } = $props();
    const t = useTranslator();
    const announcement = useListAnnouncement();
    let open = $state(false);
    const groups = $derived(blockGroups(component.blocks));

    function pick(block: BuilderBlock) {
        open = false;
        onPick(block);
    }
</script>

{#snippet name(block: BuilderBlock)}
    {#if block.icon}<Icon name={block.icon} aria-hidden="true" />{/if}
    {block.label}
{/snippet}

{#if component.blocks.length === 1}
    {@render trigger({ onclick: () => onPick(component.blocks[0]) })}
{:else if component.searchable}
    <Popover bind:open>
        <PopoverTrigger>
            {#snippet render({ props })}{@render trigger(props)}{/snippet}
        </PopoverTrigger>
        <PopoverContent align="start" class="min-w-56 p-0">
            <Command {announcement}>
                <CommandInput
                    aria-label={t('forms.fields.builder.search')}
                    placeholder={t('forms.fields.builder.search')}
                />
                <CommandEmpty>{t('forms.fields.builder.empty')}</CommandEmpty>
                <CommandList>
                    {#each groups as { heading, blocks } (heading ?? '')}
                        <CommandGroup {heading}>
                            {#each blocks as block (block.name)}
                                <CommandItem
                                    value={block.name}
                                    keywords={[block.label]}
                                    disabled={!offered(block)}
                                    onSelect={() => pick(block)}
                                >
                                    {@render name(block)}
                                </CommandItem>
                            {/each}
                        </CommandGroup>
                    {/each}
                </CommandList>
            </Command>
        </PopoverContent>
    </Popover>
{:else}
    <DropdownMenu>
        <DropdownMenuTrigger>
            {#snippet render({ props })}{@render trigger(props)}{/snippet}
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" class="min-w-56">
            {#each groups as { heading, blocks } (heading ?? '')}
                <DropdownMenuGroup>
                    {#if heading}<DropdownMenuLabel>{heading}</DropdownMenuLabel>{/if}
                    {#each blocks as block (block.name)}
                        <DropdownMenuItem disabled={!offered(block)} onSelect={() => onPick(block)}>
                            {@render name(block)}
                        </DropdownMenuItem>
                    {/each}
                </DropdownMenuGroup>
            {/each}
        </DropdownMenuContent>
    </DropdownMenu>
{/if}
