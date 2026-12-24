<script lang="ts">
    import { useShortcutHint } from '@ui-sdk/svelte/shortcuts';
    import { Kbd } from '@/components/ui/kbd';

    // As UI SDK writes the keys for the platform, `⇧⌘P` on a Mac and `Ctrl+Shift+P` elsewhere, with the names that
    // `aria-keyshortcuts` gives them for a screen reader.
    let { binding }: { binding: string } = $props();
    const hint = useShortcutHint(() => binding);
</script>

<Kbd aria-hidden="true">{hint.text}</Kbd>
<span class="sr-only">{hint.ariaKeyshortcuts}</span>
