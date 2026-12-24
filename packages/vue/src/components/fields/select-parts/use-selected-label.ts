// Selects the chosen label as the list opens and once it closes, so that what the user types replaces it.
export function useSelectedLabel(input: () => HTMLInputElement | null | undefined) {
    return {
        onOpenChange: (open: boolean, { reason }: { reason: string }) => {
            if (open && reason !== 'input-change') input()?.select();
        },
        onOpenChangeComplete: (open: boolean) => {
            if (!open && document.activeElement === input()) input()?.select();
        },
    };
}
