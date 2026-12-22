import { ComboboxInput } from '@ui-sdk/react/combobox';
import { SearchIcon } from 'lucide-react';
import { controlState } from '@/components/fields/control-state';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';

// The search at the top of a combobox's popup, in a field's look. The wrapper keeps the registry's content from drawing
// its input group on the popup's grey slab, which reads as a chosen value rather than a field to type in. A sheet moves
// the input alone into its header, which `responsive-dialog` gives the same look.
export function PopupSearch({
    label,
    placeholder,
    autoFocus = true,
}: {
    label: string;
    placeholder: string;
    autoFocus?: boolean;
}) {
    return (
        <div className="p-1 pb-0 group-data-[presentation=sheet]/combobox-content:hidden">
            <InputGroup className={cn('h-control', controlState({}))}>
                <InputGroupAddon>
                    <SearchIcon aria-hidden="true" />
                </InputGroupAddon>
                <ComboboxInput
                    autoFocus={autoFocus}
                    aria-label={label}
                    placeholder={placeholder}
                    render={<InputGroupInput />}
                />
            </InputGroup>
        </div>
    );
}
