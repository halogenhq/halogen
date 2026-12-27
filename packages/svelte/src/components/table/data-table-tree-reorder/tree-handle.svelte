<script lang="ts">
    import GripVerticalIcon from '@lucide/svelte/icons/grip-vertical';
    import { Button } from '@/components/patterns/button';
    import { NameTip, Reason } from '@/components/patterns/tip';
    import { useTranslator } from '@/lib/i18n';
    import { parts } from './parts';

    let { value, title, fixed, instructions }: { value: string; title: string; fixed: boolean; instructions: string } =
        $props();
    const t = useTranslator();
    const name = $derived(t('forms.fields.sortable.handle', { label: title }));
</script>

{#if fixed}
    <Reason text={t('table.tree.fixed', { title })}>
        {#snippet render({ props })}
            <Button {...props} variant="ghost" size="icon-sm" aria-label={name} aria-disabled="true" class="opacity-50">
                <GripVerticalIcon aria-hidden="true" />
            </Button>
        {/snippet}
    </Reason>
{:else}
    <NameTip {name}>
        {#snippet render({ props })}
            <parts.Handle
                {...props}
                {value}
                label={title}
                aria-describedby={instructions}
                class="cursor-grab touch-none active:cursor-grabbing"
            >
                {#snippet render(handle)}
                    <Button {...handle.props} variant="ghost" size="icon-sm">
                        <GripVerticalIcon aria-hidden="true" />
                    </Button>
                {/snippet}
            </parts.Handle>
        {/snippet}
    </NameTip>
{/if}
