<script lang="ts">
    import { isComposing } from '@ui-sdk/core';
    import SearchIcon from '@lucide/svelte/icons/search';
    import XIcon from '@lucide/svelte/icons/x';
    import { useShortcutHint } from '@ui-sdk/svelte/shortcuts';
    import type { HTMLInputAttributes } from 'svelte/elements';
    import AliasedIcon from '@/components/aliased-icon.svelte';
    import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
    import { Kbd } from '@/components/ui/kbd';
    import { useTranslator } from '@/lib/i18n';
    import { useKeyBindings, useSingleKeyShortcuts } from '@/lib/use-key-bindings.svelte';

    const KEYS = '/';

    // Escape clears the search, and leaves an empty one's key to what the list sits in, such as a dialog.
    let {
        hasShortcut,
        value = $bindable(),
        onClear,
        onkeydown,
        ...props
    }: Omit<HTMLInputAttributes, 'value' | 'class' | 'disabled' | 'required' | 'readonly'> & {
        // One list of the page, never a table that another page embeds, which it may have several of.
        hasShortcut: boolean;
        value: string;
        onClear: () => void;
    } = $props();

    const t = useTranslator();
    let input: HTMLElement | null = null;
    function hold(element: HTMLElement) {
        input = element;
        return () => (input = null);
    }
    const focus = () => input?.focus();
    const hint = useShortcutHint(KEYS);
    const singleKeys = useSingleKeyShortcuts();
    useKeyBindings(() =>
        hasShortcut ? [{ id: 'halogen:list-search', label: t('table.search_list'), keys: KEYS, run: focus }] : [],
    );
    const showsKey = $derived(hasShortcut && singleKeys.current);

    function onKeydown(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
        onkeydown?.(event);
        if (event.key !== 'Escape' || value === '' || isComposing(event)) return;
        event.preventDefault();
        event.stopPropagation();
        onClear();
    }
    function clear() {
        onClear();
        focus();
    }
</script>

<InputGroup
    class="min-w-0 flex-1 basis-40 @max-3xs/list:basis-full group-data-with-actions/toolbar:@max-xs/list:basis-full group-data-inline-chips/toolbar:w-70 group-data-inline-chips/toolbar:flex-initial group-data-inline-chips/toolbar:basis-auto @md/list:max-w-sm"
>
    <InputGroupInput
        class="text-ellipsis"
        {...props}
        {@attach hold}
        bind:value
        aria-label={t('table.search')}
        aria-keyshortcuts={showsKey ? hint.ariaKeyshortcuts : undefined}
        maxlength={1000}
        onkeydown={onKeydown}
    />
    <InputGroupAddon class="@max-xs/list:hidden">
        <AliasedIcon alias="tablesSearchField" fallback={SearchIcon} aria-hidden="true" />
    </InputGroupAddon>
    {#if value !== ''}
        <InputGroupAddon align="inline-end">
            <InputGroupButton size="icon-xs" aria-label={t('table.clear_search')} onclick={clear}>
                <XIcon aria-hidden="true" />
            </InputGroupButton>
        </InputGroupAddon>
    {:else if showsKey}
        <InputGroupAddon class="hidden pointer-fine:flex" align="inline-end">
            <Kbd aria-hidden="true">{hint.text}</Kbd>
        </InputGroupAddon>
    {/if}
</InputGroup>
