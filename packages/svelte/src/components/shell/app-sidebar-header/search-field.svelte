<script lang="ts">
    import SearchIcon from '@lucide/svelte/icons/search';
    import { useShortcutHint } from '@ui-sdk/svelte/shortcuts';
    import { Button } from '@/components/patterns/button';
    import { Kbd } from '@/components/ui/kbd';
    import { useTranslator } from '@/lib/i18n';
    import { chunks } from '@/lib/page-chunks';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { paletteKeys } from './palette-keys';

    // The top bar's search field, a button that looks like one and opens the command palette, so the search is in sight
    // and reachable without the keyboard. It shows the hint of the palette's first key binding (`paletteKeys`). Below
    // `md` it keeps its icon alone, named by its label.
    let { onOpen }: { onOpen: () => void } = $props();
    const t = useTranslator();
    const panel = usePanel();
    const hint = useShortcutHint(() => paletteKeys(panel.current).split(' ')[0]);
    const isPhone = useIsBelow(() => 'md');
</script>

<Button
    variant={isPhone.current ? 'ghost' : 'outline'}
    size={isPhone.current ? 'icon-sm' : 'default'}
    aria-haspopup="dialog"
    aria-keyshortcuts={hint.ariaKeyshortcuts}
    onclick={() => onOpen()}
    onpointerdown={() => void chunks.commandPalette()}
    onfocus={() => void chunks.commandPalette()}
    class="md:w-56 md:justify-start md:text-muted-foreground"
>
    <SearchIcon aria-hidden="true" />
    <span class="max-md:sr-only">{t('layout.search')}</span>
    <Kbd aria-hidden="true" class="ms-auto max-md:hidden">{hint.text}</Kbd>
</Button>
