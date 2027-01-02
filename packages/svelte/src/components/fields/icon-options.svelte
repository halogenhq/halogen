<script module lang="ts">
    import { iconGrid } from '@halogenhq/core/icon-grid';
    import { createParts } from '@ui-sdk/svelte/primitive';

    const parts = createParts(iconGrid, { root: 'div', row: 'div', cell: 'div' });

    const COLUMNS = 7;
    const CELL_SIZE = 40;
</script>

<script lang="ts">
    import { iconLabel, type Icon as IconName } from '@halogenhq/core';
    import SearchIcon from '@lucide/svelte/icons/search';
    import Icon from '@/components/icon.svelte';
    import { NameTip, SharedTips } from '@/components/patterns/tip';
    import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import { useIcons } from './use-icons.svelte';

    let {
        url,
        label,
        chosen,
        onSelect,
    }: { url: string; label: string; chosen: IconName | null; onSelect: (icon: string) => void } = $props();
    const t = useTranslator();
    let grid: HTMLElement | null = null;
    let search = $state('');
    const icons = useIcons(
        () => url,
        () => search.trim(),
    );
    const width = `${COLUMNS * CELL_SIZE}px`;

    function holdGrid(element: HTMLElement) {
        grid = element;
        return () => {
            if (grid === element) grid = null;
        };
    }

    function onkeydown(event: KeyboardEvent) {
        // Enter would submit the form around the field.
        if (event.key === 'Enter') event.preventDefault();
        if (event.key !== 'ArrowDown') return;
        event.preventDefault();
        grid?.querySelector<HTMLElement>('[role=gridcell][tabindex="0"]')?.focus();
    }
</script>

<InputGroup>
    <InputGroupAddon align="inline-start"><SearchIcon aria-hidden="true" /></InputGroupAddon>
    <InputGroupInput
        bind:value={search}
        type="search"
        aria-label={t('forms.fields.icon.search')}
        placeholder={t('forms.fields.icon.search')}
        autocomplete="off"
        spellcheck={false}
        {onkeydown}
    />
</InputGroup>
{#if icons.found && icons.found.icons.length > 0}
    {const found = $derived(icons.found)}
    <!-- A search starts from the top. -->
    {#key found.search}
        <parts.Root
            {@attach holdGrid}
            count={found.icons.length}
            columns={COLUMNS}
            cellSize={CELL_SIZE}
            aria-label={label}
            class="relative h-60 max-w-full overflow-y-auto overscroll-contain"
            style={styleOf({ width })}
            {onSelect}
            onEnd={icons.loadMore}
        >
            {#snippet children(state)}
                <SharedTips>
                    <div role="presentation" style={styleOf({ height: `${state.size}px` })}>
                        {#each state.rows as { index, start } (index)}
                            <parts.Row id={String(index)} {index} {start} class="flex w-full">
                                {#each found.icons.slice(index * COLUMNS, (index + 1) * COLUMNS) as icon, col (icon)}
                                    <NameTip name={iconLabel(icon)}>
                                        {#snippet render({ props })}
                                            <parts.Cell
                                                {...props}
                                                id={`${index}:${col}`}
                                                value={icon}
                                                row={index}
                                                {col}
                                                selected={icon === chosen}
                                                style={styleOf({
                                                    width: `${100 / COLUMNS}%`,
                                                    height: `${CELL_SIZE}px`,
                                                })}
                                                class="flex cursor-pointer items-center justify-center rounded-md border border-transparent outline-none hover:bg-accent focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:ring-inset aria-selected:bg-accent aria-selected:text-accent-foreground"
                                            >
                                                <Icon name={icon} aria-hidden="true" class="size-5" />
                                            </parts.Cell>
                                        {/snippet}
                                    </NameTip>
                                {/each}
                            </parts.Row>
                        {/each}
                    </div>
                </SharedTips>
            {/snippet}
        </parts.Root>
    {/key}
{:else}
    <p
        role={icons.failed ? 'alert' : undefined}
        class="flex h-60 max-w-full items-center justify-center text-sm text-muted-foreground"
        style={styleOf({ width })}
    >
        {#if icons.failed}
            {t('forms.fields.icon.failed')}
        {:else}
            {icons.found ? t('forms.fields.icon.empty') : t('forms.fields.select.searching')}
        {/if}
    </p>
{/if}
