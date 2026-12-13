// The registry's fields take a translucent grey fill in dark mode; Halogen's show the surface under them, card or
// popover, as in light mode, inside the same 3:1 boundary.
export const fieldSurface = 'dark:bg-transparent';

// An outline control beside them takes the same surface, and the card in light mode, over the registry's page grey.
export const controlSurface = 'bg-card dark:bg-transparent';

// The registry's ghost button keeps a menu trigger's open fill, which a disclosure's toggle would read as pressed.
export const disclosureToggle = 'aria-expanded:bg-transparent aria-expanded:hover:bg-muted';

// A box of chips is one control high while its chips fit a line: the registry's inset would make it taller than a
// compact control.
export const chipsBox = 'min-h-control py-0.5';

// An editable control keeps the foreground for its value where the registry's invalid field colours it. Read-only
// and disabled ones read as text: a dashed edge, or a hairline and muted text at full opacity, where the registry
// fades the control. They win over the registry's states as important utilities.
export function controlState({ readOnly, disabled }: { readOnly?: boolean | null; disabled?: boolean }) {
    if (disabled) return 'border-border bg-transparent! text-muted-foreground opacity-100!';
    return readOnly ? 'border-dashed bg-transparent! text-foreground' : `text-foreground ${fieldSurface}`;
}

// The control inside an input group, whose group draws the state.
export function groupControlState({ disabled }: { disabled?: boolean }) {
    return disabled ? 'text-muted-foreground opacity-100!' : 'text-foreground';
}
