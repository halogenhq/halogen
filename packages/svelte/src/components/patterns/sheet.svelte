<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { SheetClose, SheetContent as RegistrySheetContent } from '@/components/ui/sheet';
    import { useTranslator } from '@/lib/i18n';

    // The registry's close button says "Close" in English, so this one takes the panel's language.
    let { children: content, showCloseButton = true, ...props }: ComponentProps<typeof RegistrySheetContent> = $props();
    const t = useTranslator();
</script>

<RegistrySheetContent data-halogen-sheet="" showCloseButton={false} {...props}>
    {#snippet children(state)}
        {@render content?.(state)}
        {#if showCloseButton}
            <!-- On a heading's first line. -->
            <SheetClose aria-label={t('layout.close')}>
                {#snippet render({ props })}
                    <Button variant="ghost" size="icon-sm" class="absolute end-3 top-3" {...props}>
                        <XIcon aria-hidden="true" />
                    </Button>
                {/snippet}
            </SheetClose>
        {/if}
    {/snippet}
</RegistrySheetContent>
