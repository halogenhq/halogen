// A field sits on the card in light mode, as an outline control beside it does, so a row on the page has one fill. In
// dark mode it shows the surface under it, card or popover, where the registry's take a translucent grey.
export const fieldSurface = 'bg-card dark:bg-transparent';

// An outline control takes the field's surface, over the registry's page grey and grey slab, and the foreground for
// its label, which the registry leaves to the text around it, as a drop zone's muted hint.
export const controlSurface = 'bg-card text-foreground dark:bg-transparent';

// The registry's ghost button keeps a menu trigger's open fill, which a disclosure's toggle would read as pressed.
export const disclosureToggle = 'aria-expanded:bg-transparent aria-expanded:hover:bg-muted';

// An outline disclosure's toggle keeps the control surface while open, as a ghost one keeps none.
export const outlineDisclosureToggle =
    'aria-expanded:bg-card dark:aria-expanded:bg-transparent aria-expanded:hover:bg-muted dark:aria-expanded:hover:bg-input/50';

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
