// A field sits on the card in light mode, as an outline control beside it does, so a row on the page has one fill. In
// dark mode it shows the surface under it, card or popover, where the registry's take a translucent grey.
export const fieldSurface = 'bg-card dark:bg-transparent';

// A select among values, as a cell's or a stat's range, shows its value and its chevron at rest, so that a column of them
// isn't a column of boxes. Its box shows as the pointer or the focus reaches it, while its list is open, when its value is
// refused, and always on a touch screen.
export const quietSurface =
    'border-transparent bg-transparent dark:border-transparent dark:bg-transparent hover:border-input dark:hover:border-input focus-visible:border-ring dark:focus-visible:border-ring aria-expanded:border-input dark:aria-expanded:border-input aria-invalid:border-destructive dark:aria-invalid:border-destructive pointer-coarse:border-input dark:pointer-coarse:border-input';

// An outline control takes the field's surface, over the registry's page grey and grey slab, and the foreground for
// its label, which the registry leaves to the text around it, as a drop zone's muted hint. It acts and holds no value, so
// dark mode draws its hairline as light mode does, where the registry gives it a field's edge.
export const controlSurface =
    'bg-card text-foreground dark:border-border dark:bg-transparent dark:hover:bg-accent dark:focus-visible:border-ring dark:aria-expanded:bg-accent';

// The registry's ghost button keeps a menu trigger's open fill, which a disclosure's toggle would read as pressed.
export const disclosureToggle = 'aria-expanded:bg-transparent aria-expanded:hover:bg-accent';

// An outline disclosure's toggle keeps the control surface while open, as a ghost one keeps none.
export const outlineDisclosureToggle =
    'aria-expanded:bg-card dark:aria-expanded:bg-transparent aria-expanded:hover:bg-accent dark:aria-expanded:hover:bg-accent';

// A box of chips is one control high while its chips fit a line: the registry's inset would make it taller than a
// compact control. A chip that reorders takes the inset of the registry's own.
export const chipsBox = 'min-h-control py-0.5 has-data-[slot=sortable-item]:px-1';

export const quietEdge = 'border-border dark:border-border';

// An editable control keeps the foreground for its value where the registry's invalid field colours it. A field that
// the user can't change, read-only or disabled, has one look: its value in the foreground inside a quiet edge without a
// fill, at full opacity where the registry fades the control. A dashed edge means a drop target alone. The fill and the
// opacity win over the registry's states as important utilities, and the focus wins over the edge.
export function controlState({ readOnly, disabled }: { readOnly?: boolean | null; disabled?: boolean }) {
    return readOnly || disabled
        ? `${quietEdge} bg-transparent! text-foreground opacity-100! dark:focus-visible:border-ring dark:has-focus-visible:border-ring`
        : `text-foreground ${fieldSurface}`;
}

// The control inside an input group, whose group draws the state.
export function groupControlState({ disabled }: { disabled?: boolean }) {
    return disabled ? 'text-foreground opacity-100!' : 'text-foreground';
}
