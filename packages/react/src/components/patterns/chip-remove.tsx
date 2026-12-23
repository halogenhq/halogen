import { ComboboxChipRemove } from '@ui-sdk/react/combobox';
import { XIcon } from 'lucide-react';
import { Button } from '@/components/patterns/button';

// The button that removes a combobox's chip, named for the chip in the panel's language, in place of the registry
// chip's own (`showRemove={false}`), whose name is English.
export function ChipRemove({ label }: { label: string }) {
    return (
        <ComboboxChipRemove
            render={<Button variant="ghost" iconOnly size="xs" className="relative hit-area" />}
            className="-ms-1 opacity-50 hover:opacity-100"
            aria-label={label}
        >
            <XIcon aria-hidden="true" className="pointer-events-none" />
        </ComboboxChipRemove>
    );
}
