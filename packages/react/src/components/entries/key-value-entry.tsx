import { isBlankText, keyValuePairs, type KeyValueEntry } from '@halogenhq/core';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';

export function KeyValueEntryContent({ component, value }: { component: KeyValueEntry; value: unknown }) {
    const t = useTranslator();
    const rows = keyValuePairs(value);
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
                    {rows.map(([key, text], index) => (
                        <TableRow key={`${index}:${key}`}>
                            <TableCell className="font-medium wrap-anywhere whitespace-normal">
                                <bdi>{key}</bdi>
                            </TableCell>
                            <TableCell className="wrap-anywhere whitespace-normal text-muted-foreground">
                                <bdi>{isBlankText(text) ? '—' : text}</bdi>
                            </TableCell>
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
        </div>
    );
}
