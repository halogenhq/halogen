// The tags field: the record's tags as chips, and a combobox that searches the field's type through the field's options
// as the user types. A suggestion adds its tag by ID, and the last one adds the typed name as a new tag, which the
// server creates for a user whom the field lets.
const SVG = 'http://www.w3.org/2000/svg';

// Lucide's `x`, which the panel's own chips draw.
function cross() {
    const svg = document.createElementNS(SVG, 'svg');
    for (const [name, value] of Object.entries({
        viewBox: '0 0 24 24',
        fill: 'none',
        stroke: 'currentColor',
        'stroke-width': '2',
        'stroke-linecap': 'round',
        'stroke-linejoin': 'round',
        'aria-hidden': 'true',
    })) {
        svg.setAttribute(name, value);
    }
    svg.appendChild(document.createElementNS(SVG, 'path')).setAttribute('d', 'M18 6 6 18M6 6l12 12');
    return svg;
}

class SpatieTagsInput extends HTMLElement {
    #value = [];
    #labels = { remove: '', create: '', empty: '', placeholder: '' };
    #options;
    #disabled = false;
    #controlId = '';
    #describedBy;
    #error;
    // The typed name that the suggestions answer, whether its search answered, how many tags it found, and those of
    // them that the field doesn't hold.
    #text = '';
    #answered = false;
    #matched = 0;
    #found = [];
    #active = -1;
    #searches = 0;
    #typing;
    #chips;
    #input;
    #popup;
    #empty;
    #list;

    set value(value) {
        this.#value = Array.isArray(value) ? value : [];
        this.#render();
    }

    get value() {
        return this.#value;
    }

    set props(props) {
        this.#labels = props?.labels ?? this.#labels;
        this.#render();
    }

    set options(options) {
        this.#options = options;
    }

    set disabled(disabled) {
        this.#disabled = disabled;
        this.#render();
    }

    set controlId(id) {
        this.#controlId = id;
        this.#render();
    }

    set describedBy(ids) {
        this.#describedBy = ids;
        this.#render();
    }

    set error(error) {
        this.#error = error;
        this.#render();
    }

    connectedCallback() {
        if (!this.#input) {
            this.className = 'halogen-input halogen-tags';
            // A group frames the chips and the input, and a press on the frame types into the input.
            this.setAttribute('role', 'group');
            this.addEventListener('click', (event) => {
                if (event.target === this) this.#input?.focus();
            });
            this.#chips = this.appendChild(document.createElement('ul'));
            this.#chips.className = 'halogen-tags-chips';
            this.#input = this.appendChild(document.createElement('input'));
            this.#input.type = 'text';
            this.#input.autocomplete = 'off';
            this.#input.setAttribute('role', 'combobox');
            this.#input.setAttribute('aria-autocomplete', 'list');
            this.#popup = this.appendChild(document.createElement('div'));
            this.#popup.className = 'halogen-tags-popup';
            this.#empty = this.#popup.appendChild(document.createElement('p'));
            this.#empty.className = 'halogen-tags-empty';
            this.#empty.setAttribute('role', 'status');
            this.#list = this.#popup.appendChild(document.createElement('ul'));
            this.#list.className = 'halogen-tags-suggestions';
            this.#list.setAttribute('role', 'listbox');
            this.#input.addEventListener('input', () => this.#search());
            this.#input.addEventListener('keydown', (event) => this.#key(event));
            this.#input.addEventListener('blur', () => this.#close());
        }
        this.#render();
    }

    disconnectedCallback() {
        clearTimeout(this.#typing);
    }

    #search() {
        clearTimeout(this.#typing);
        const text = this.#input?.value.trim() ?? '';
        const searched = ++this.#searches;
        this.#suggest(text, [], false);
        if (text === '' || !this.#options) return;
        this.#typing = setTimeout(async () => {
            let found = [];
            try {
                found = (await this.#options?.search(text)) ?? [];
            } catch {
                found = [];
            }
            if (searched === this.#searches) this.#suggest(text, found, true);
        }, 200);
    }

    #suggest(text, found, answered) {
        const chosen = new Set(this.#value.map((tag) => String(tag.id)));
        this.#text = text;
        this.#answered = answered;
        this.#matched = found.length;
        this.#found = found.filter((option) => !chosen.has(option.value));
        this.#active = this.#suggestions().length > 0 ? 0 : -1;
        this.#render();
    }

    #close() {
        clearTimeout(this.#typing);
        ++this.#searches;
        this.#suggest('', [], false);
    }

    // The found tags, then the typed name as a new tag unless a found tag or a chosen one has it.
    #suggestions() {
        const suggestions = this.#found.map((option) => ({ id: Number(option.value), name: option.label }));
        const named = (name) => name.toLocaleLowerCase() === this.#text.toLocaleLowerCase();
        const known = suggestions.some((tag) => named(tag.name)) || this.#value.some((tag) => named(tag.name));
        if (this.#answered && this.#text !== '' && !known) suggestions.push({ name: this.#text });
        return suggestions;
    }

    #key(event) {
        const input = this.#input;
        if (!input) return;
        const suggestions = this.#suggestions();
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            if (suggestions.length === 0) return;
            const step = event.key === 'ArrowDown' ? 1 : -1;
            this.#active = (this.#active + step + suggestions.length) % suggestions.length;
            this.#render();
        } else if (event.key === 'Enter') {
            event.preventDefault();
            const text = input.value.trim();
            const tag = suggestions[this.#active] ?? (text === '' ? undefined : { name: text });
            if (tag) this.#add(tag);
        } else if (event.key === 'Escape') {
            this.#close();
        } else if (event.key === 'Backspace' && input.value === '' && this.#value.length > 0) {
            this.#change(this.#value.slice(0, -1));
        }
    }

    // A new tag of a held tag's name, whatever its case, is that tag, which the server finds by its name or slug.
    #add(tag) {
        const same = (held) =>
            tag.id === undefined
                ? held.name.toLocaleLowerCase() === tag.name.toLocaleLowerCase()
                : held.id === tag.id;
        if (this.#input) this.#input.value = '';
        this.#close();
        if (!this.#value.some(same)) this.#change([...this.#value, tag]);
    }

    #change(value) {
        this.#value = value;
        this.#render();
        this.dispatchEvent(new CustomEvent('halogen-change', { bubbles: true, detail: value }));
    }

    #word(label, name) {
        return label.replaceAll(':name', () => name);
    }

    #render() {
        const [chips, input, popup, empty, list] = [this.#chips, this.#input, this.#popup, this.#empty, this.#list];
        if (!chips || !input || !popup || !empty || !list) return;
        const suggestions = this.#suggestions();
        input.id = this.#controlId;
        input.disabled = this.#disabled;
        input.placeholder = this.#disabled ? '' : this.#labels.placeholder;
        input.setAttribute('aria-invalid', String(Boolean(this.#error)));
        if (this.#describedBy) input.setAttribute('aria-describedby', this.#describedBy);
        else input.removeAttribute('aria-describedby');
        const listId = `${this.#controlId}-suggestions`;
        list.id = listId;
        input.setAttribute('aria-controls', listId);
        input.setAttribute('aria-expanded', String(suggestions.length > 0));
        chips.replaceChildren(
            ...this.#value.map((tag, at) => {
                const chip = document.createElement('li');
                chip.className = 'halogen-chip';
                chip.appendChild(document.createElement('span')).textContent = tag.name;
                if (this.#disabled) return chip;
                const remove = chip.appendChild(document.createElement('button'));
                remove.type = 'button';
                remove.append(cross());
                remove.setAttribute('aria-label', this.#word(this.#labels.remove, tag.name));
                remove.addEventListener('click', () => this.#change(this.#value.filter((_, kept) => kept !== at)));
                return chip;
            }),
        );
        empty.hidden = !this.#answered || this.#matched > 0;
        empty.textContent = empty.hidden ? '' : this.#labels.empty;
        popup.hidden = empty.hidden && suggestions.length === 0;
        list.replaceChildren(
            ...suggestions.map((tag, at) => {
                const item = document.createElement('li');
                item.id = `${listId}-${at}`;
                item.setAttribute('role', 'option');
                item.setAttribute('aria-selected', String(at === this.#active));
                item.textContent = tag.id === undefined ? this.#word(this.#labels.create, tag.name) : tag.name;
                item.addEventListener('mousedown', (event) => {
                    event.preventDefault();
                    this.#add(tag);
                });
                return item;
            }),
        );
        if (this.#active >= 0) input.setAttribute('aria-activedescendant', `${listId}-${this.#active}`);
        else input.removeAttribute('aria-activedescendant');
    }
}

customElements.define('spatie-tags-input', SpatieTagsInput);
