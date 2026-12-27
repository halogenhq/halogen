<script lang="ts">
    import { isBlankText, keyValuePairs, type KeyValueEntry } from '@halogenhq/core';
    import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
    import { useTranslator } from '@/lib/i18n';

    let { component, value }: { component: KeyValueEntry; value: unknown } = $props();
    const t = useTranslator();
    const rows = $derived(keyValuePairs(value));
</script>

{#if rows.length === 0}
    <p class="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>
{:else}
    <div class="overflow-hidden rounded-md border">
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHead>{component.keyLabel ?? t('forms.fields.key_value.key')}</TableHead>
                    <TableHead>{component.valueLabel ?? t('forms.fields.key_value.value')}</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {#each rows as [key, text], index (`${index}:${key}`)}
                    <TableRow>
                        <TableCell class="font-medium wrap-anywhere whitespace-normal"><bdi>{key}</bdi></TableCell>
                        <TableCell class="wrap-anywhere whitespace-normal text-muted-foreground">
                            <bdi>{isBlankText(text) ? '—' : text}</bdi>
                        </TableCell>
                    </TableRow>
                {/each}
            </TableBody>
        </Table>
    </div>
{/if}
