/**
 * The classes that show that the user can't change a typed control, apart from an editable control and from each other:
 * a read-only control shows its value in full on a transparent surface with a dashed edge, and a disabled one sits on
 * the inset surface in muted text at full opacity, where the registry's faded control all but disappears on the dark
 * theme. They override the registry's own, so they win as important utilities.
 */
export function controlState({ readOnly, disabled }: { readOnly?: boolean | null; disabled?: boolean }) {
    if (disabled) return 'bg-inset! text-muted-foreground opacity-100!';
    return readOnly ? 'border-dashed bg-transparent!' : undefined;
}

/** The classes of the control inside an input group, whose group shows its state (`controlState`). */
export function groupControlState({ disabled }: { disabled?: boolean }) {
    return disabled ? 'text-muted-foreground opacity-100!' : undefined;
}
