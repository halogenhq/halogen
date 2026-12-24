<script lang="ts">
    import type { Paginator } from '@halogenhq/core';
    import { pageTurn, typedPage, type PageChange } from '@halogenhq/core/table';
    import { Input } from '@/components/ui/input';
    import { useTranslator } from '@/lib/i18n';

    let { records, onTurn }: { records: Paginator; onTurn: (changes: PageChange) => void } = $props();

    const t = useTranslator();
    let text = $state('');

    function jump() {
        const page = typedPage(text, records.last_page);
        if (page === null) return;
        text = '';
        onTurn(pageTurn(records, page));
    }
</script>

<Input
    class="w-28"
    type="number"
    inputmode="numeric"
    min={1}
    max={records.last_page}
    bind:value={() => text, (value) => (text = String(value ?? ''))}
    placeholder={t('table.pagination.jump')}
    aria-label={t('table.pagination.jump')}
    onkeydown={(event) => event.key === 'Enter' && jump()}
/>
