// The panel's utilities win over a plugin's, so a state that changes what one of them sets needs `!`.
export const BUTTON =
    'inline-flex not-pointer-coarse:h-8 pointer-coarse:h-11 items-center justify-center gap-1.5 rounded-lg px-2.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50';

export const OUTLINE =
    'border border-border bg-background hover:bg-muted! dark:border-input! dark:bg-input/30! dark:hover:bg-input/50!';

export const PRIMARY = 'bg-primary text-primary-foreground hover:bg-primary/80!';
