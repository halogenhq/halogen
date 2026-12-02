import { CopyIcon } from 'lucide-react';
import { toast } from 'sonner';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Button } from '@/components/ui/button';

/** Text, cut after `limit` characters with the whole text on hover, and with a copy button when `copyable`. */
export function TextColumnCell({ column, value }: ColumnCellProps) {
    if (isBlank(value)) return <Placeholder />;
    const text = typeof value === 'object' ? JSON.stringify(value) : String(value);
    const characters = Array.from(text);
    const limit = typeof column.limit === 'number' && column.limit > 0 ? column.limit : undefined;
    const cut = limit !== undefined && characters.length > limit;

    return (
        <span className="inline-flex items-center gap-1">
            <span title={cut ? text : undefined}>
                {cut ? `${characters.slice(0, limit).join('').trimEnd()}…` : text}
            </span>
            {column.copyable === true && (
                <Button variant="ghost" size="icon-xs" aria-label={`Copy ${column.label}`} onClick={() => copy(text)}>
                    <CopyIcon />
                </Button>
            )}
        </span>
    );
}

async function copy(text: string) {
    try {
        await navigator.clipboard.writeText(text);
        toast.success('Copied to the clipboard');
    } catch {
        toast.error('Could not copy to the clipboard');
    }
}
