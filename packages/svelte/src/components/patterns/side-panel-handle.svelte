<script module lang="ts">
    import { sidePanelHandle } from '@halogenhq/core/side-panel';
    import { createParts } from '@ui-sdk/svelte/primitive';

    const { Root } = createParts(sidePanelHandle, { root: 'div' });
</script>

<script lang="ts">
    import { useTranslator } from '@/lib/i18n';

    // The edge between the page and the side panel, which the pointer drags and the arrow keys move. A chunk of its own,
    // which only an open panel loads.
    let {
        width = $bindable(),
        panel,
        onWidthCommit,
    }: {
        width: number;
        // The panel's element ID, which the handle sizes.
        panel: string;
        onWidthCommit: (width: number) => void;
    } = $props();
    const t = useTranslator();
</script>

<Root
    bind:width
    {onWidthCommit}
    aria-label={t('layout.resize_side_panel')}
    aria-controls={panel}
    class="absolute inset-y-0 -start-1 z-10 w-2 cursor-col-resize touch-none outline-none after:absolute after:inset-y-0 after:start-1 after:w-px after:bg-transparent hover:after:bg-ring focus-visible:after:bg-ring"
/>
