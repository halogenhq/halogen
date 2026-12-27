import type { FormStore, SaveButton } from '@halogenhq/core';
import { Button, type ButtonSize } from '@/components/patterns/button';
import { useFormSelector } from '@/hooks/use-form-store';

type Props = {
    store: FormStore;
    size?: ButtonSize;
    // The button whose save runs.
    sent?: string;
    disabled: boolean;
    onPress: (button: SaveButton, element: HTMLElement) => void;
};

// None submits the form, so that Enter stays with the form's own save.
export function SaveButtons({ store, size, sent, disabled, onPress }: Props) {
    const buttons = useFormSelector(store, (form) => form.saveButtons);
    return buttons.map((button) => (
        <Button
            key={button.name}
            type="button"
            variant="outline"
            size={size}
            pending={sent === button.name}
            disabled={disabled}
            onClick={(event) => onPress(button, event.currentTarget)}
        >
            {button.label}
        </Button>
    ));
}
