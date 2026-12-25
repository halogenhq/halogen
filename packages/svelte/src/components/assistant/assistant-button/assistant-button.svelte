<script lang="ts">
    import MessageSquareTextIcon from '@lucide/svelte/icons/message-square-text';
    import { Button } from '@/components/patterns/button';
    import { useIsSidePanelOpen } from '@/components/patterns/side-panel';
    import { NameTip } from '@/components/patterns/tip';
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { availableKeys } from '@/lib/use-key-bindings.svelte';
    import { keysOf, load, toggleAssistant } from './owners';

    // The top bar's button, which alone of the assistant loads with a page.
    const t = useTranslator();
    const panel = usePanel();
    const assistant = $derived(panel.current.assistant);
    const isOpen = useIsSidePanelOpen('assistant');
</script>

{#if assistant}
    <NameTip name={t('assistant.open')} keys={availableKeys(keysOf(assistant)) || undefined} container={body}>
        <!-- The narrowest screen's bar keeps its room for the link back: the command palette has the assistant. -->
        {#snippet render({ props, state, children })}
            <Button
                variant="ghost"
                size="icon-sm"
                class="pointer-coarse:max-xs:hidden"
                aria-expanded={isOpen.current}
                {...props}
                onclick={toggleAssistant}
                onpointerdown={() => void load()}
                onfocus={() => void load()}
            >
                {@render children?.(state)}
            </Button>
        {/snippet}
        <MessageSquareTextIcon aria-hidden="true" />
    </NameTip>
{/if}
