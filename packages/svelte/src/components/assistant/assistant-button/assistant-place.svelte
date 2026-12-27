<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { load } from './owners';

    const Assistant = lazyPart(load, 'Assistant');
</script>

<script lang="ts">
    import { onMount } from 'svelte';
    import { usePageOffer } from '@/components/assistant/page-offer.svelte';
    import { useSidePanel } from '@/components/patterns/side-panel';
    import Portal from '@/components/portal.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useKeyBindings } from '@/lib/use-key-bindings.svelte';
    import { owners, reachAssistant, type Owner } from './owners';

    let { keys, description }: { keys: string; description?: string } = $props();

    const t = useTranslator();
    const panel = useSidePanel('assistant', () => ({
        title: t('assistant.title'),
        description,
    }));
    // The assistant's code may still be on its way as the shortcut asks for the composer, which then takes the focus as it
    // shows, unless the panel closes first.
    let focusComposer: (() => void) | null = null;
    let focusOnShow = false;
    function composerShows(focus: (() => void) | null) {
        focusComposer = focus;
        if (!focus || !focusOnShow) return;
        focusOnShow = false;
        focus();
    }
    $effect(() => {
        if (!panel.isOpen) focusOnShow = false;
    });

    const owner: Owner = {
        toggle: () => (panel.isOpen ? panel.close() : panel.open()),
        reach: () => {
            if (!panel.isOpen) panel.open();
            else if (panel.hasFocus()) panel.close();
            else if (focusComposer) focusComposer();
            else focusOnShow = true;
        },
        ask: () => {
            focusOnShow = !panel.isOpen;
            if (panel.isOpen) focusComposer?.();
            else panel.open();
        },
    };
    onMount(() => {
        owners.add(owner);
        return () => owners.delete(owner);
    });

    useKeyBindings(() => [
        { id: 'halogen:assistant', label: t('assistant.open'), keys, isPanel: true, run: reachAssistant },
    ]);
    usePageOffer();
</script>

<Portal to={panel.target}>
    <Suspense><Assistant tools={panel.tools} onComposer={composerShows} /></Suspense>
</Portal>
