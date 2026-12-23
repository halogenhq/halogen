// A select among values, as a cell's or a stat's range, shows its value and its chevron at rest, so that a column of them
// isn't a column of boxes. Its box shows as the pointer or the focus reaches it, while its list is open, when its value is
// refused, and always on a touch screen.
export const quietSurface =
    'border-transparent bg-transparent dark:border-transparent dark:bg-transparent hover:border-input dark:hover:border-input focus-visible:border-ring dark:focus-visible:border-ring aria-expanded:border-input dark:aria-expanded:border-input aria-invalid:border-destructive dark:aria-invalid:border-destructive pointer-coarse:border-input dark:pointer-coarse:border-input';

// A box of chips is one control high while its chips fit a line: the registry's inset would make it taller than a
// compact control. A chip that reorders takes the inset of the registry's own.
export const chipsBox = 'min-h-8 py-0.5 has-data-[slot=sortable-item]:px-1';

export const quietEdge = 'border-border dark:border-border';

// An editable control keeps the foreground for its value where the registry's invalid field colours it. A field that
// the user can't change, read-only or disabled, has one look: its value in the foreground inside a quiet edge without a
// fill, at full opacity where the registry fades the control. A dashed edge means a drop target alone. The fill and the
// opacity win over the registry's states as important utilities, and the focus wins over the edge.
export function controlState({ readOnly, disabled }: { readOnly?: boolean | null; disabled?: boolean }) {
    return readOnly || disabled
        ? `${quietEdge} bg-transparent! text-foreground opacity-100! dark:focus-visible:border-ring dark:has-focus-visible:border-ring`
        : 'text-foreground';
}

// The control inside an input group, whose group draws the state.
export function groupControlState({ disabled }: { disabled?: boolean }) {
    return disabled ? 'text-foreground opacity-100!' : 'text-foreground';
}
