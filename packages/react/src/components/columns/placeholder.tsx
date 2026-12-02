/** What a cell shows for a missing value. */
export function Placeholder() {
    return (
        <span className="text-muted-foreground" aria-label="Empty">
            —
        </span>
    );
}

export function isBlank(value: unknown) {
    return value === null || value === undefined || value === '';
}
