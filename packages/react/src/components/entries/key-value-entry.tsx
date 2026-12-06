import type { KeyValueEntry } from '@halogenhq/core';
import { isBlank } from '@/components/columns/placeholder';
import { valueText } from '@/components/columns/text-column';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';

/**
 * A map's keys and values in a table of two columns, headed by `keyLabel` and `valueLabel`, as a key-value field
 * edits them. An empty map shows the entry's `placeholder`.
 */
export function KeyValueEntryContent({ component, value }: { component: KeyValueEntry; value: unknown }) {
    const t = useTranslator();
    const rows = value && typeof value === 'object' && !Array.isArray(value) ? Object.entries(value) : [];
    if (!rows.length) return <p className="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>;
    return (
        <div className="overflow-hidden rounded-md border">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>{component.keyLabel ?? t('forms.fields.key_value.key')}</TableHead>
                        <TableHead>{component.valueLabel ?? t('forms.fields.key_value.value')}</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {rows.map(([key, item]) => (
                        <TableRow key={key}>
                            <TableCell className="font-medium whitespace-normal">{key}</TableCell>
                            <TableCell className="whitespace-normal text-muted-foreground">
                                {isBlank(item) ? '—' : valueText(item)}
                            </TableCell>
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
        </div>
    );
}
