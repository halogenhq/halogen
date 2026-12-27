import { icon } from './icons.js';
import { BUTTON, OUTLINE, PRIMARY } from './styles.js';

// The window of `MediaUpload` that offers the files of every record, which the field loads the first time it opens: a
// native modal dialog with a search, and the newest files that match as checkboxes, or as radios for a collection of one.

/**
 * @typedef {import('@halogenhq/core').SelectOption} Option
 * @typedef {{ id: string, single: boolean, room: number, held: Set<string>, search: (text: string) => Promise<Option[]>, translate: (key: string, replacements?: object) => string, onAdd: (options: Option[]) => void, onClose: () => void }} Options
 */

const TYPING = 200;

// The server answers one more when more match.
const MOST_SHOWN = 50;

export class ExistingFiles {
    #dialog = document.createElement('dialog');
    #input = document.createElement('input');
    #list = document.createElement('fieldset');
    #status = document.createElement('p');
    #add;
    /** @type {Options} */
    #options;
    /** @type {Map<string, Option>} */
    #chosen = new Map();
    #found = '';
    #searches = 0;
    #typing;

    /** @param {Options} options */
    constructor(options) {
        this.#options = options;
        const { id, translate, onClose } = options;
        const dialog = this.#dialog;
        dialog.className =
            'm-auto w-full max-w-[calc(100%-2rem)] flex-col gap-4 rounded-xl bg-popover p-4 text-sm text-popover-foreground outline-1 outline-foreground/10 backdrop:window-scrim backdrop:backdrop-blur-xs open:flex sm:max-w-lg';
        dialog.setAttribute('aria-labelledby', `${id}-title`);
        dialog.setAttribute('closedby', 'any');
        // The form around the field, or the panel's own dialog, hears neither this window's Enter nor its Escape.
        dialog.addEventListener('keydown', (event) => {
            event.stopPropagation();
            if (event.key === 'Enter' && event.target instanceof HTMLInputElement) event.preventDefault();
        });
        dialog.addEventListener('close', () => {
            clearTimeout(this.#typing);
            this.#searches += 1;
            dialog.remove();
            onClose();
        });

        const title = dialog.appendChild(document.createElement('h2'));
        title.id = `${id}-title`;
        title.className = 'text-base leading-none font-medium';
        title.textContent = translate('existing');

        const input = dialog.appendChild(this.#input);
        input.type = 'text';
        input.autocomplete = 'off';
        input.enterKeyHint = 'search';
        input.placeholder = translate('existingSearch');
        input.setAttribute('aria-label', translate('existingSearch'));
        input.className =
            'not-pointer-coarse:h-8 pointer-coarse:h-11 w-full min-w-0 rounded-lg border border-input bg-transparent px-2.5 py-1 text-base placeholder:text-muted-foreground focus-visible:border-ring focus-visible:outline-3 focus-visible:outline-ring/50 md:text-sm dark:bg-input/30';
        input.addEventListener('input', () => {
            clearTimeout(this.#typing);
            this.#typing = setTimeout(() => void this.#search(), TYPING);
        });

        const list = dialog.appendChild(this.#list);
        list.className = '-mx-2 h-80 max-h-[50dvh] min-w-0 overflow-y-auto overscroll-contain aria-busy:opacity-50';
        list.setAttribute('aria-labelledby', title.id);

        const footer = dialog.appendChild(document.createElement('div'));
        footer.className = '-mx-4 -mb-4 flex items-center gap-2 rounded-b-xl border-t border-border bg-muted/50 p-4';
        const status = footer.appendChild(this.#status);
        status.className = 'min-w-0 flex-1 text-xs text-muted-foreground';
        status.setAttribute('role', 'status');
        footer.append(this.#button(translate('existingCancel'), OUTLINE, () => dialog.close()));
        this.#add = footer.appendChild(
            this.#button(translate('existingAdd'), PRIMARY, () => {
                options.onAdd([...this.#chosen.values()]);
                dialog.close();
            }),
        );
        this.#count();
    }

    /** @param {HTMLElement} parent */
    open(parent) {
        parent.append(this.#dialog);
        this.#dialog.showModal();
        this.#input.focus();
        void this.#search();
    }

    close() {
        this.#dialog.close();
    }

    async #search() {
        const search = ++this.#searches;
        this.#list.setAttribute('aria-busy', 'true');
        /** @type {Option[] | undefined} */
        let found;
        try {
            found = await this.#options.search(this.#input.value.trim());
        } catch {
            found = undefined;
        }
        if (search !== this.#searches) return;
        this.#list.removeAttribute('aria-busy');
        const { held, translate } = this.#options;
        const offered = found?.slice(0, MOST_SHOWN).filter((option) => !held.has(option.value)) ?? [];
        if (offered.length > 0) {
            this.#list.replaceChildren(...offered.map((option) => this.#row(option)));
        } else {
            const empty = document.createElement('p');
            empty.className = 'flex h-full items-center justify-center p-4 text-center text-muted-foreground';
            empty.textContent = translate(found ? 'existingNone' : 'existingFailed');
            this.#list.replaceChildren(empty);
        }
        this.#list.scrollTop = 0;
        const count = offered.length;
        if (!found) this.#found = translate('existingFailed');
        else this.#found = translate(found.length > MOST_SHOWN ? 'existingNewest' : 'existingFound', { count });
        this.#count();
    }

    /** @param {Option} option */
    #row(option) {
        const { id, single } = this.#options;
        const row = document.createElement('label');
        row.className =
            'mx-2 flex items-center gap-3 rounded-lg p-2 hover:bg-accent has-checked:bg-accent has-focus-visible:outline-2 has-focus-visible:-outline-offset-2 has-focus-visible:outline-ring';
        const input = row.appendChild(document.createElement('input'));
        input.type = single ? 'radio' : 'checkbox';
        if (single) input.name = `${id}-existing`;
        input.className = 'size-4 shrink-0 accent-primary outline-none';
        input.checked = this.#chosen.has(option.value);
        input.addEventListener('change', () => {
            if (single) this.#chosen.clear();
            if (input.checked) this.#chosen.set(option.value, option);
            else this.#chosen.delete(option.value);
            this.#count();
        });

        const preview = row.appendChild(document.createElement('span'));
        preview.className =
            'flex size-10 shrink-0 items-center justify-center overflow-hidden rounded-md bg-muted text-muted-foreground';
        preview.append(icon('file', 'size-5'));
        if (option.image) {
            const image = document.createElement('img');
            image.className = 'size-full object-cover';
            image.alt = '';
            image.loading = 'lazy';
            image.addEventListener('error', () => preview.replaceChildren(icon('file', 'size-5')));
            image.src = option.image;
            preview.replaceChildren(image);
        }

        const text = row.appendChild(document.createElement('span'));
        text.className = 'flex min-w-0 grow flex-col';
        const name = text.appendChild(document.createElement('span'));
        name.className = 'truncate font-medium';
        name.textContent = option.label;
        // The space keeps the two apart in the control's name.
        text.append(' ');
        const about = text.appendChild(document.createElement('span'));
        about.className = 'truncate text-xs text-muted-foreground';
        about.textContent = option.description ?? '';
        return row;
    }

    #count() {
        const { single, room, translate } = this.#options;
        const count = this.#chosen.size;
        const isFull = !single && count > room;
        this.#add.disabled = count === 0 || isFull;
        this.#status.classList.toggle('text-destructive', isFull);
        this.#status.classList.toggle('text-muted-foreground', !isFull);
        const chosen = count > 0 ? translate('existingChosen', { count }) : '';
        this.#status.textContent = isFull
            ? translate('existingTooMany', { count: room })
            : [this.#found, chosen].filter((text) => text !== '').join(' · ');
    }

    #button(text, className, onClick) {
        const button = document.createElement('button');
        button.type = 'button';
        button.className = `${BUTTON} ${className}`;
        button.textContent = text;
        button.addEventListener('click', onClick);
        return button;
    }
}
