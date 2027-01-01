<script lang="ts">
    import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import CornerDownLeftIcon from '@lucide/svelte/icons/corner-down-left';
    import { Kbd, KbdGroup } from '@/components/ui/kbd';
    import { useTranslator } from '@/lib/i18n';

    // The arrows and Enter as icons, since a platform's names for them are English words outside Apple's, and Escape as
    // the word on its key, which Apple's ⎋ glyph doesn't read as; a keyboard user hears the list's own semantics, so the
    // hints are for the eye alone, and a touch screen, whatever its width, has none.
    const t = useTranslator();
</script>

<div
    aria-hidden="true"
    class="flex flex-wrap items-center gap-x-4 gap-y-1 border-t bg-muted/50 px-4 py-2 text-xs text-muted-foreground max-md:hidden pointer-coarse:hidden"
>
    <span class="flex items-center gap-1.5">
        <KbdGroup>
            <Kbd><ArrowUpIcon /></Kbd><Kbd><ArrowDownIcon /></Kbd>
        </KbdGroup>
        {t('command_palette.keys.move')}
    </span>
    <span class="flex items-center gap-1.5">
        <Kbd><CornerDownLeftIcon /></Kbd>
        {t('command_palette.keys.open')}
    </span>
    <span class="flex items-center gap-1.5">
        <Kbd>{t('command_palette.keys.escape')}</Kbd>
        {t('command_palette.keys.close')}
    </span>
</div>
