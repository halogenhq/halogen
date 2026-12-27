<script lang="ts">
    import type { Dashboard, Widget } from '@halogenhq/core';
    import { addWidget, widgetLabel } from '@halogenhq/core/dashboard-layout';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import RotateCcwIcon from '@lucide/svelte/icons/rotate-ccw';
    import { announce } from '@ui-sdk/core';
    import ConfirmDialog from '@/components/confirm-dialog.svelte';
    import type { ButtonSize } from '@/components/patterns/button';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuItem,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import ToolButton from './tool-button.svelte';
    import { useArranging } from './use-arranging';

    let { dashboard, size }: { dashboard: Dashboard; size: ButtonSize } = $props();
    const t = useTranslator();
    const { arrange, reset } = useArranging(() => dashboard);
    const layout = $derived(dashboard.layout!);
    let asking = $state(false);
    let resetButton: HTMLElement | null = null;

    function hold(element: HTMLElement) {
        resetButton = element;
        return () => (resetButton = null);
    }
    function add(widget: Widget) {
        arrange(addWidget(widget.name));
        announce(t('widgets.layout.added', { label: widgetLabel(widget) }));
    }
    function startOver() {
        reset();
        announce(t('widgets.layout.was_reset'));
    }
</script>

<ToolButton
    name={t('widgets.layout.reset')}
    variant="ghost"
    {size}
    disabled={!layout.customized}
    onclick={() => (asking = true)}
    {@attach hold}
>
    <RotateCcwIcon aria-hidden="true" />
</ToolButton>
<DropdownMenu>
    <DropdownMenuTrigger>
        {#snippet render({ props })}
            <ToolButton
                {...props}
                name={t('widgets.layout.add')}
                variant="outline"
                {size}
                disabled={layout.hidden.length === 0}
            >
                <PlusIcon aria-hidden="true" />
            </ToolButton>
        {/snippet}
    </DropdownMenuTrigger>
    <DropdownMenuContent class="w-max max-w-(--available-width)" align="end">
        {#each layout.hidden as widget (widget.name)}
            <DropdownMenuItem onSelect={() => add(widget)}>{widgetLabel(widget)}</DropdownMenuItem>
        {/each}
    </DropdownMenuContent>
</DropdownMenu>
<ConfirmDialog
    bind:open={asking}
    title={t('widgets.layout.reset_title')}
    description={t('widgets.layout.reset_description')}
    submit={t('widgets.layout.reset')}
    onConfirm={startOver}
    finalFocus={() => resetButton}
/>
