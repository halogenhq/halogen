<script lang="ts">
    import PanelLeftIcon from '@lucide/svelte/icons/panel-left';
    import { Button } from '@/components/patterns/button';
    import { NameTip } from '@/components/patterns/tip';
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';
    import { SIDEBAR_KEYS, useShellSidebar } from '@/lib/use-shell-sidebar.svelte';
    import { SIDEBAR_ID } from './sidebar-id';

    // Pulled out by `class` where its icon, rather than its box, lines up with what is under it.
    let { class: className }: { class?: string } = $props();
    const t = useTranslator();
    const shell = useShellSidebar();
</script>

<NameTip name={t('layout.sidebar.toggle')} keys={SIDEBAR_KEYS} container={body}>
    {#snippet render({ props })}
        <Button
            variant="ghost"
            size="icon-sm"
            {...props}
            class={className}
            data-sidebar="trigger"
            aria-expanded={shell.expanded}
            aria-controls={shell.overPage ? undefined : SIDEBAR_ID}
            onclick={() => shell.toggle()}
        >
            <PanelLeftIcon aria-hidden="true" class="rtl:rotate-180" />
        </Button>
    {/snippet}
</NameTip>
