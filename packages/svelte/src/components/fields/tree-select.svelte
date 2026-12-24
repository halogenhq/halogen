<script module lang="ts">
    import type { SelectOption } from '@halogenhq/core';
    import type { TreeItemData } from '@ui-sdk/svelte/tree';

    // Each option goes under the one whose value is its `parent`.
    export function nest(options: SelectOption[]): TreeItemData[] {
        const children = new Map<string | null, SelectOption[]>();
        for (const option of options) {
            const parent = option.parent ?? null;
            children.set(parent, [...(children.get(parent) ?? []), option]);
        }
        // Only what hangs from the root shows, so an option whose parent is missing leaves with its own children.
        const under = (parent: string | null): TreeItemData[] =>
            (children.get(parent) ?? []).map((option) => {
                const nested = under(option.value);
                return nested.length > 0
                    ? { value: option.value, label: option.label, children: nested }
                    : { value: option.value, label: option.label };
            });
        return under(null);
    }

    function branches(items: TreeItemData[]): string[] {
        return items.flatMap((item) => (item.children ? [item.value, ...branches(item.children)] : []));
    }

    // They start expanded, so that the chosen option shows.
    function ancestors(options: SelectOption[], value: string | null): string[] {
        const parents = new Map(options.map((option) => [option.value, option.parent ?? null]));
        const above: string[] = [];
        let parent = value === null ? null : (parents.get(value) ?? null);
        while (parent !== null && !above.includes(parent)) {
            above.push(parent);
            parent = parents.get(parent) ?? null;
        }
        return above;
    }
</script>

<script lang="ts">
    import { errorId, type FieldProps, type TreeSelect } from '@halogenhq/core';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { Tree } from '@ui-sdk/svelte/tree';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { ClearButton, toKey } from '@/components/fields/select-parts';
    import SelectButton from '@/components/patterns/select.svelte';
    import { Field, FieldDescription, FieldError } from '@/components/ui/field';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { cn } from '@/lib/cn';
    import { useJson } from '@/lib/http.svelte';
    import { useTranslator } from '@/lib/i18n';
    import TreeOptions from './tree-options.svelte';

    // Loads the records as it mounts. A record whose parent the options leave out, such as the record being edited, is
    // left out with everything under it.
    let {
        id,
        component,
        value,
        error,
        disabled,
        onChange,
        onBlur,
        ariaDescribedBy,
        optionsUrl,
        optionLabel,
        recordKey,
    }: FieldProps<TreeSelect> & {
        // The URL of the form's owner, under which the tree loads its records.
        optionsUrl: string;
        optionLabel?: string;
        // Goes with the load of a tree that ignores the record being edited.
        recordKey?: string;
    } = $props();
    const t = useTranslator();
    let box: HTMLElement;
    let open = $state(false);

    const loaded = useJson<unknown>(() => `${optionsUrl}/fields/${encodeURIComponent(component.name)}/options`, {
        params: () =>
            component.relationship.ignoreRecord && recordKey !== undefined ? { record: recordKey } : undefined,
    });
    const options = $derived(Array.isArray(loaded.data) ? (loaded.data as SelectOption[]) : []);
    const failed = $derived(loaded.error !== undefined || (!loaded.loading && !Array.isArray(loaded.data)));
    const items = $derived(nest(options));

    const chosen = $derived(toKey(value));
    const label = $derived(
        chosen === null
            ? (component.placeholder ?? (disabled ? '—' : t('forms.fields.select.placeholder')))
            : (options.find((option) => option.value === chosen)?.label ?? optionLabel ?? chosen),
    );
    const clearable = $derived(component.nullable && !component.required && chosen !== null && !disabled);

    function choose(next: string | null | undefined) {
        onChange(next ?? null);
        open = false;
    }

    function clear() {
        onChange(null);
        box.querySelector<HTMLElement>('[aria-haspopup]')?.focus();
    }
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <div bind:this={box} class="relative">
        <Popover bind:open>
            <PopoverTrigger>
                {#snippet render({ props })}
                    <SelectButton
                        {...props}
                        {id}
                        type="button"
                        {disabled}
                        aria-invalid={!!error}
                        aria-describedby={ariaDescribedBy}
                        class="max-md:text-base"
                        onblur={onBlur}
                    >
                        <span class={cn('truncate', chosen === null && 'text-muted-foreground', clearable && 'pe-8')}>
                            {label}
                        </span>
                        {#if !disabled}<ChevronDownIcon class="text-muted-foreground" />{/if}
                    </SelectButton>
                {/snippet}
            </PopoverTrigger>
            <PopoverContent align="start" class="max-h-80 w-(--anchor-width) overflow-y-auto p-1">
                {#if failed}
                    <p class="p-2 text-sm">{t('forms.fields.select.failed')}</p>
                {:else if items.length === 0}
                    <p class="p-2 text-sm text-muted-foreground">
                        {loaded.loading ? t('forms.fields.select.searching') : t('forms.fields.select.empty')}
                    </p>
                {:else}
                    <Tree
                        aria-label={component.label}
                        {items}
                        bind:value={() => chosen, choose}
                        defaultExpanded={component.expanded ? branches(items) : ancestors(options, chosen)}
                        expandOnPress={false}
                    >
                        <TreeOptions {items} />
                    </Tree>
                {/if}
            </PopoverContent>
        </Popover>
        {#if clearable}<ClearButton onclick={clear} />{/if}
    </div>
    <FieldHelperText {id} {component} {value} />
    {#if failed}<FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>{/if}
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
