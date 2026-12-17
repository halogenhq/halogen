/**
 * The tags field: the record's tags as chips, and an input that searches the field's type through the field's options
 * as the user types. Choosing a suggestion adds the tag by its ID, and Enter on text that no suggestion matches adds a
 * new tag by its name, which the server creates for a user whom the field lets create tags.
 *
 * @typedef {{ id?: number, name: string }} Tag
 * @typedef {import('@halogenhq/core').HalogenFieldElement<null, Tag[]>} Field
 */
class SpatieTagsInput extends HTMLElement {
    /** @type {Tag[]} */
    #value = [];
    /** @type {Field['options'] | undefined} */
    #options;
    #disabled = false;
    #controlId = '';
    /** @type {Field['describedBy']} */
    #describedBy;
    /** @type {Field['error']} */
    #error;
    /** @type {{ value: string, label: string }[]} */
    #found = [];
    #active = -1;
    #searched = 0;
    /** @type {ReturnType<typeof setTimeout> | undefined} */
    #typing;
    /** @type {HTMLUListElement | undefined} */
    #chips;
    /** @type {HTMLInputElement | undefined} */
    #input;
    /** @type {HTMLUListElement | undefined} */
    #list;

    /** @param {Field['value']} value */
    set value(value) {
        this.#value = Array.isArray(value) ? value : [];
        this.#render();
    }

    get value() {
        return this.#value;
    }

    /** @param {Field['options']} options */
    set options(options) {
        this.#options = options;
    }

    /** @param {boolean} disabled */
    set disabled(disabled) {
        this.#disabled = disabled;
        this.#render();
    }

    /** @param {string} id */
    set controlId(id) {
        this.#controlId = id;
        this.#render();
    }

    /** @param {Field['describedBy']} ids */
    set describedBy(ids) {
        this.#describedBy = ids;
        this.#render();
    }

    /** @param {Field['error']} error */
    set error(error) {
        this.#error = error;
        this.#render();
    }

    connectedCallback() {
        if (!this.#input) {
            this.className = 'halogen-tags';
            this.#chips = this.appendChild(document.createElement('ul'));
            this.#chips.className = 'halogen-tags-chips';
            this.#input = this.appendChild(document.createElement('input'));
            this.#input.type = 'text';
            this.#input.autocomplete = 'off';
            this.#input.setAttribute('role', 'combobox');
            this.#input.setAttribute('aria-autocomplete', 'list');
            this.#list = this.appendChild(document.createElement('ul'));
            this.#list.className = 'halogen-tags-suggestions';
            this.#list.setAttribute('role', 'listbox');
            this.#input.addEventListener('input', () => this.#search());
            this.#input.addEventListener('keydown', (event) => this.#key(event));
            this.#input.addEventListener('blur', () => setTimeout(() => this.#suggest([]), 150));
        }
        this.#render();
    }

    disconnectedCallback() {
        clearTimeout(this.#typing);
    }

    #search() {
        clearTimeout(this.#typing);
        const text = this.#input?.value.trim() ?? '';
        if (text === '' || !this.#options) {
            this.#suggest([]);
            return;
        }
        const searched = ++this.#searched;
        this.#typing = setTimeout(async () => {
            try {
                const found = await this.#options?.search(text);
                if (searched === this.#searched) this.#suggest(found ?? []);
            } catch {
                if (searched === this.#searched) this.#suggest([]);
            }
        }, 200);
    }

    /** @param {{ value: string, label: string }[]} found */
    #suggest(found) {
        const chosen = new Set(this.#value.map((tag) => String(tag.id)));
        this.#found = found.filter((option) => !chosen.has(option.value));
        this.#active = this.#found.length > 0 ? 0 : -1;
        this.#render();
    }

    /** @param {KeyboardEvent} event */
    #key(event) {
        const input = this.#input;
        if (!input) return;
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            if (this.#found.length === 0) return;
            const step = event.key === 'ArrowDown' ? 1 : -1;
            this.#active = (this.#active + step + this.#found.length) % this.#found.length;
            this.#render();
        } else if (event.key === 'Enter') {
            event.preventDefault();
            const option = this.#found[this.#active];
            const text = input.value.trim();
            if (option) this.#add({ id: Number(option.value), name: option.label });
            else if (text !== '') this.#add({ name: text });
        } else if (event.key === 'Escape') {
            this.#suggest([]);
        } else if (event.key === 'Backspace' && input.value === '' && this.#value.length > 0) {
            this.#change(this.#value.slice(0, -1));
        }
    }

    /** @param {Tag} tag */
    #add(tag) {
        const same = (/** @type {Tag} */ held) =>
            tag.id === undefined ? held.id === undefined && held.name === tag.name : held.id === tag.id;
        if (this.#input) this.#input.value = '';
        this.#found = [];
        if (!this.#value.some(same)) this.#change([...this.#value, tag]);
        else this.#render();
    }

    /** @param {Tag[]} value */
    #change(value) {
        this.#value = value;
        this.#render();
        this.dispatchEvent(new CustomEvent('halogen-change', { bubbles: true, detail: value }));
    }

    #render() {
        const [chips, input, list] = [this.#chips, this.#input, this.#list];
        if (!chips || !input || !list) return;
        input.id = this.#controlId;
        input.disabled = this.#disabled;
        input.toggleAttribute('aria-invalid', Boolean(this.#error));
        if (this.#describedBy) input.setAttribute('aria-describedby', this.#describedBy);
        else input.removeAttribute('aria-describedby');
        const listId = `${this.#controlId}-suggestions`;
        list.id = listId;
        input.setAttribute('aria-controls', listId);
        input.setAttribute('aria-expanded', String(this.#found.length > 0));
        chips.replaceChildren(
            ...this.#value.map((tag, at) => {
                const chip = document.createElement('li');
                chip.className = 'halogen-tags-chip';
                chip.append(tag.name);
                const remove = chip.appendChild(document.createElement('button'));
                remove.type = 'button';
                remove.disabled = this.#disabled;
                remove.textContent = '×';
                remove.setAttribute('aria-label', `Remove ${tag.name}`);
                remove.addEventListener('click', () => this.#change(this.#value.filter((_, kept) => kept !== at)));
                return chip;
            }),
        );
        list.hidden = this.#found.length === 0;
        list.replaceChildren(
            ...this.#found.map((option, at) => {
                const item = document.createElement('li');
                item.id = `${listId}-${at}`;
                item.setAttribute('role', 'option');
                item.setAttribute('aria-selected', String(at === this.#active));
                item.textContent = option.label;
                item.addEventListener('mousedown', (event) => {
                    event.preventDefault();
                    this.#add({ id: Number(option.value), name: option.label });
                });
                return item;
            }),
        );
        if (this.#active >= 0) input.setAttribute('aria-activedescendant', `${listId}-${this.#active}`);
        else input.removeAttribute('aria-activedescendant');
    }
}

customElements.define('spatie-tags-input', SpatieTagsInput);
