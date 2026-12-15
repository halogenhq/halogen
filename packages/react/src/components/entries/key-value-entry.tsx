import { isObject, type KeyValueEntry } from '@halogenhq/core';
import { isBlank } from '@/components/columns/placeholder';
import { valueText } from '@/components/columns/text-column';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';

export function KeyValueEntryContent({ component, value }: { component: KeyValueEntry; value: unknown }) {
    const t = useTranslator();
    const rows = isObject(value) ? Object.entries(value) : [];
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
