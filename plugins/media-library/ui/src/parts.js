import { html, nothing } from 'lit';
import { File as FileIcon, X } from 'lucide-static';
import { icon } from './icons.js';

// What the field and its windows share. The panel's utilities win over a plugin's, so a state that changes what one of
// them sets needs `!`.

export const BUTTON =
    'inline-flex not-pointer-coarse:h-8 pointer-coarse:h-11 items-center justify-center gap-1.5 rounded-lg px-2.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50';

export const OUTLINE = 
    'text-foreground border border-border bg-background hover:bg-muted! dark:border-input! dark:bg-input/30! dark:hover:bg-input/50!';

export const PRIMARY = 'bg-primary text-primary-foreground hover:bg-primary/80!';

// A file's icon, under its image if it has one that loads.
export function thumbnail(source, size) {
    return html`
        <span
            class="relative flex shrink-0 items-center justify-center overflow-hidden rounded-sm bg-muted text-muted-foreground ${size}"
        >
            ${icon(FileIcon)}
            ${source
                ? html`<img
                      class="absolute inset-0 size-full bg-muted object-cover"
                      alt=""
                      loading="lazy"
                      src=${source}
                      @error=${(event) => (event.target.hidden = true)}
                  />`
                : nothing}
        </span>
    `;
}

/**
 * The platform's modal dialog, which the element that draws it opens. The form around the field, or the panel's own
 * dialog, hears neither the Enter nor the Escape of this one.
 * @param {{ id: string, title: string, description?: string, close: string, size: string, content: unknown, footer: unknown, focused?: boolean, closedby?: string, onEnter?: () => void, onClose: () => void }} options
 */
export function dialog({
    id,
    title,
    description,
    close,
    size,
    content,
    footer,
    focused = false,
    closedby = 'any',
    onEnter,
    onClose,
}) {
    const typed = (event) => {
        event.stopPropagation();
        // The Enter that ends an input method's word, which Safari sends after the word has ended, with its key code.
        if (event.isComposing || event.keyCode === 229) return;
        if (event.key !== 'Enter' || !(event.target instanceof HTMLInputElement)) return;
        event.preventDefault();
        onEnter?.();
    };
    return html`
        <dialog
            class="m-auto w-full max-w-[calc(100%-2rem)] flex-col gap-4 rounded-xl bg-popover p-4 text-sm text-popover-foreground outline-1 outline-foreground/10 backdrop:window-scrim dark:backdrop:window-scrim-dark open:flex ${size}"
            aria-labelledby="${id}-title"
            aria-describedby=${description ? `${id}-description` : nothing}
            closedby=${closedby}
            ?autofocus=${focused}
            @keydown=${typed}
            @close=${onClose}
        >
            <h2 id="${id}-title" class="pe-8 text-base leading-none font-medium">${title}</h2>
            ${description ? html`<p id="${id}-description" class="text-muted-foreground">${description}</p>` : nothing}
            ${content}
            <div class="-mx-4 -mb-4 flex items-center gap-2 rounded-b-xl border-t border-border bg-muted/50 p-4">
                ${footer}
            </div>
            <button
                type="button"
                class="absolute end-3 top-3 inline-flex size-7 items-center justify-center rounded-md hover:bg-muted! focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                aria-label=${close}
                @click=${(event) => event.currentTarget.closest('dialog').close()}
            >
                ${icon(X)}
            </button>
        </dialog>
    `;
}
