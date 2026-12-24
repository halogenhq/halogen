<script lang="ts">
    import SearchIcon from '@lucide/svelte/icons/search';
    import XIcon from '@lucide/svelte/icons/x';
    import { CommandInput } from '@ui-sdk/svelte/command';
    import { Button } from '@/components/patterns/button';
    import { DialogClose } from '@/components/ui/dialog';
    import { useTranslator } from '@/lib/i18n';

    // A phone has no Escape, so a button beside the input closes the palette there.
    let { placeholder }: { placeholder: string } = $props();
    const t = useTranslator();
</script>

<div class="flex h-13 shrink-0 items-center gap-3 border-b ps-4 pe-2">
    <SearchIcon aria-hidden="true" class="size-4 shrink-0 text-muted-foreground" />
    <CommandInput
        aria-label={placeholder}
        {placeholder}
        class="h-full min-w-0 flex-1 bg-transparent text-base outline-none placeholder:text-muted-foreground"
    />
    <DialogClose aria-label={t('layout.close')}>
        {#snippet render({ props })}
            <Button variant="ghost" size="icon" {...props} class="sm:hidden"><XIcon aria-hidden="true" /></Button>
        {/snippet}
    </DialogClose>
</div>
