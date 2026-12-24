<script lang="ts">
    import { isBlankText, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH } from '@halogenhq/core';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import { useTranslator } from '@/lib/i18n';

    // How much an arrow key changes the width, in pixels.
    const WIDTH_STEP = 16;

    // An empty field gives the column its own width again.
    let {
        width,
        label,
        onWidth,
    }: { width: number | undefined; label: string; onWidth: (width: number | undefined) => void } = $props();

    const t = useTranslator();
    const id = $props.id();
    let typed = $state<string | null>(null);

    function commit() {
        if (typed === null) return;
        const value = Number(typed);
        onWidth(isBlankText(typed) || !Number.isFinite(value) ? undefined : value);
        typed = null;
    }
</script>

<div class="flex flex-col gap-1.5">
    <Label for={id}>{label}</Label>
    <Input
        {id}
        type="number"
        inputmode="numeric"
        min={MIN_COLUMN_WIDTH}
        max={MAX_COLUMN_WIDTH}
        step={WIDTH_STEP}
        placeholder={t('table.layout.auto')}
        bind:value={() => typed ?? (width === undefined ? '' : String(width)), (next) => (typed = String(next ?? ''))}
        onblur={commit}
        onkeydown={(event) => event.key === 'Enter' && commit()}
    />
</div>
