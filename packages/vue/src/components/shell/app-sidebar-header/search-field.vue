<script setup lang="ts">
import { SearchIcon } from '@lucide/vue';
import { useShortcutHint } from '@ui-sdk/vue/shortcuts';
import { Button } from '@/components/patterns/button';
import { Kbd } from '@/components/ui/kbd';
import { useTranslator } from '@/lib/i18n';
import { chunks } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';
import { paletteKeys } from './palette-keys';

// The top bar's search field, a button that looks like one and opens the command palette, so the search is in sight
// and reachable without the keyboard. It shows the hint of the palette's first key binding (`paletteKeys`). Below `md`
// it keeps its icon alone, named by its label.
const t = useTranslator();
const panel = usePanel();
const { text: hint, ariaKeyshortcuts } = useShortcutHint(() => paletteKeys(panel.value).split(' ')[0]);
const phone = useIsBelow('md');
</script>

<template>
    <Button
        :variant="phone ? 'ghost' : 'outline'"
        :size="phone ? 'icon-sm' : 'default'"
        aria-haspopup="dialog"
        :aria-keyshortcuts="ariaKeyshortcuts"
        @pointerdown="chunks.commandPalette"
        @focus="chunks.commandPalette"
        class="md:w-56 md:justify-start md:text-muted-foreground"
    >
        <SearchIcon aria-hidden="true" />
        <span class="max-md:sr-only">{{ t('layout.search') }}</span>
        <Kbd aria-hidden="true" class="ms-auto max-md:hidden">{{ hint }}</Kbd>
    </Button>
</template>
