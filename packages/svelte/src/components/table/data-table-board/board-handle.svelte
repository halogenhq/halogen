<script lang="ts">
    import GripVerticalIcon from '@lucide/svelte/icons/grip-vertical';
    import { Part } from '@ui-sdk/svelte/primitive';
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { NameTip } from '@/components/patterns/tip';
    import { useTranslator } from '@/lib/i18n';
    import { useBoardPart } from './parts';

    let { value, label, instructions }: { value: string; label: string; instructions: string } = $props();
    const t = useTranslator();
    const handle = useBoardPart('handle', () => ({ value }));
</script>

<NameTip name={t('table.board.handle', { label })}>
    {#snippet render({ props })}
        <Part
            tag="button"
            part={handle}
            props={{
                ...props,
                'aria-describedby': instructions,
                class: 'relative hit-area cursor-grab touch-none text-muted-foreground active:cursor-grabbing',
                render: grip,
            }}
        />
    {/snippet}
</NameTip>

{#snippet grip({ props }: { props: ComponentProps<typeof Button> })}
    <Button variant="ghost" size="icon-xs" {...props}><GripVerticalIcon aria-hidden="true" /></Button>
{/snippet}
