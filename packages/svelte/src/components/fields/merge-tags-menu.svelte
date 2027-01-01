<script lang="ts">
    import { typeMergeTag, type MergeTag } from '@halogenhq/core';
    import BracesIcon from '@lucide/svelte/icons/braces';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { InputGroupButton } from '@/components/ui/input-group';
    import { useTranslator } from '@/lib/i18n';

    // Inserts a tag at the caret of the text input that `inputId` names, which takes the focus back to type on. Closed
    // without a tag, the menu gives it to its button.
    let { inputId, tags }: { inputId: string; tags: MergeTag[] } = $props();
    const t = useTranslator();
    let button = $state.raw<HTMLElement | null>(null);
    const group = $derived(button?.closest<HTMLElement>('[data-slot=input-group]'));
    let inserted: HTMLInputElement | null = null;

    function hold(element: HTMLElement) {
        button = element;
        return () => (button = null);
    }

    function insert(tag: MergeTag) {
        const input = document.getElementById(inputId) as HTMLInputElement;
        typeMergeTag(input, tag);
        inserted = input;
    }
</script>

<DropdownMenu onOpenChange={(open: boolean) => open && (inserted = null)}>
    <DropdownMenuTrigger {@attach hold}>
        {#snippet render({ props })}
            <InputGroupButton {...props} size="icon-xs" aria-label={t('forms.fields.editor.merge_tags')}>
                <BracesIcon />
            </InputGroupButton>
        {/snippet}
    </DropdownMenuTrigger>
    <DropdownMenuContent
        anchor={group ?? undefined}
        align="end"
        class="w-auto min-w-48"
        finalFocus={() => inserted ?? button}
    >
        <DropdownMenuGroup>
            {#each tags as tag (tag.name)}
                <DropdownMenuItem onSelect={() => insert(tag)}>{tag.label}</DropdownMenuItem>
            {/each}
        </DropdownMenuGroup>
    </DropdownMenuContent>
</DropdownMenu>
