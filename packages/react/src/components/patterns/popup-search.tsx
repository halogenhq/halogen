import { ComboboxInput } from '@/components/ui/combobox';

// The search at the top of a combobox's popup. A sheet moves the input alone into its header.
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
        <ComboboxInput
            autoFocus={autoFocus}
            showTrigger={false}
            aria-label={label}
            placeholder={placeholder}
            className="group-data-[presentation=sheet]/combobox-content:hidden"
        />
    );
}
