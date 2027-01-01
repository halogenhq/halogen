import { html, LitElement, nothing } from 'lit';
import { live } from 'lit/directives/live.js';
import { repeat } from 'lit/directives/repeat.js';
import { BUTTON, dialog, OUTLINE, PRIMARY, thumbnail } from './parts.js';

const TYPING = 200;

// The server answers one more when more match.
const MOST_SHOWN = 50;

/**
 * The window that offers the files of every record: a search, and the newest files that match as checkboxes, or as
 * radios for a collection of one. It says `choose` with those that the user adds, and `close` once it is closed.
 * @typedef {import('@halogenhq/core').SelectOption} Option
 */
class ExistingFiles extends LitElement {
    static properties = {
        dialogId: { attribute: false },
        isSingle: { attribute: false },
        room: { attribute: false },
        held: { attribute: false },
        search: { attribute: false },
        t: { attribute: false },
        _found: { state: true },
        _chosen: { state: true },
        _isBusy: { state: true },
    };

    #searches = 0;
    #typing;

    constructor() {
        super();
        this.dialogId = '';
        this.isSingle = false;
        this.room = Infinity;
        /** @type {string[]} */
        this.held = [];
        /** @type {(text: string) => Promise<Option[]>} */
        this.search = () => Promise.resolve([]);
        /** @type {import('./words.js').Translate} */
        this.t = (key) => key;
        // Null once a search failed.
        /** @type {Option[] | null | undefined} */
        this._found = undefined;
        /** @type {Map<string, Option>} */
        this._chosen = new Map();
        this._isBusy = false;
    }

    createRenderRoot() {
        return this;
    }

    firstUpdated() {
        this.querySelector('dialog')?.showModal();
        void this.#find('');
    }

    updated(changed) {
        if (changed.has('_found')) /** @type {HTMLElement} */ (this.querySelector('fieldset')).scrollTop = 0;
    }

    disconnectedCallback() {
        super.disconnectedCallback();
        clearTimeout(this.#typing);
    }

    render() {
        const { dialogId, t } = this;
        const close = () => this.querySelector('dialog')?.close();
        const count = this._chosen.size;
        const isFull = !this.isSingle && count > this.room;
        return dialog({
            id: dialogId,
            title: t('existing'),
            close: t('close'),
            size: 'sm:max-w-lg!',
            onClose: () => this.dispatchEvent(new Event('close')),
            content: html`
                <input
                    type="text"
                    class="halogen-input"
                    autocomplete="off"
                    autofocus
                    enterkeyhint="search"
                    placeholder=${t('existingSearch')}
                    aria-label=${t('existingSearch')}
                    @input=${this.#type}
                />
                <fieldset
                    class="-mx-2 h-80 max-h-[50dvh] min-w-0 overflow-y-auto overscroll-contain aria-busy:opacity-50"
                    aria-labelledby="${dialogId}-title"
                    aria-busy=${this._isBusy ? 'true' : nothing}
                >
                    ${this.#rows()}
                </fieldset>
            `,
            footer: html`
                <p
                    class="min-w-0 flex-1 text-xs ${isFull ? 'text-destructive' : 'text-muted-foreground'}"
                    role="status"
                >
                    ${isFull ? t('existingTooMany', { count: this.room }) : this.#counts()}
                </p>
                <button type="button" class="${BUTTON} ${OUTLINE}" @click=${close}>${t('existingCancel')}</button>
                <button
                    type="button"
                    class="${BUTTON} ${PRIMARY}"
                    ?disabled=${count === 0 || isFull}
                    @click=${() => {
                        this.dispatchEvent(new CustomEvent('choose', { detail: [...this._chosen.values()] }));
                        close();
                    }}
                >
                    ${t('existingAdd')}
                </button>
            `,
        });
    }

    // Without those that the collection holds already, whose copy has no use.
    get #offered() {
        return (this._found ?? []).slice(0, MOST_SHOWN).filter(({ value }) => !this.held.includes(value));
    }

    #rows() {
        const offered = this.#offered;
        if (offered.length > 0) {
            return repeat(
                offered,
                ({ value }) => value,
                (option) => this.#row(option),
            );
        }
        const text = this._found === null ? 'existingFailed' : 'existingNone';
        return html`<p class="flex h-full items-center justify-center p-4 text-center text-muted-foreground">
            ${this._found === undefined ? '' : this.t(text)}
        </p>`;
    }

    /** @param {Option} option */
    #row(option) {
        return html`
            <label
                class="mx-2 flex items-center gap-3 rounded-lg p-2 hover:bg-accent has-checked:bg-accent has-focus-visible:outline-2 has-focus-visible:-outline-offset-2 has-focus-visible:outline-ring"
            >
                <input
                    type=${this.isSingle ? 'radio' : 'checkbox'}
                    name="${this.dialogId}-existing"
                    class="size-4 shrink-0 accent-primary outline-none"
                    .checked=${live(this._chosen.has(option.value))}
                    @change=${(event) => this.#mark(option, event.target.checked)}
                />
                ${thumbnail(option.image, 'size-10')}
                <span class="flex min-w-0 grow flex-col">
                    <span class="truncate font-medium">${option.label}</span>
                    <span class="truncate text-xs text-muted-foreground">${option.description}</span>
                </span>
            </label>
        `;
    }

    #counts() {
        const { t, _found: found } = this;
        const count = this.#offered.length;
        const chosen = this._chosen.size;
        return [
            found === null && t('existingFailed'),
            found && t(found.length > MOST_SHOWN ? 'existingNewest' : 'existingFound', { count }),
            chosen > 0 && t('existingChosen', { count: chosen }),
        ]
            .filter(Boolean)
            .join(' · ');
    }

    /** @param {Option} option */
    #mark(option, isChosen) {
        const chosen = new Map(this.isSingle ? [] : this._chosen);
        if (isChosen) chosen.set(option.value, option);
        else chosen.delete(option.value);
        this._chosen = chosen;
    }

    #type({ target }) {
        clearTimeout(this.#typing);
        this.#typing = setTimeout(() => void this.#find(target.value.trim()), TYPING);
    }

    async #find(text) {
        const search = ++this.#searches;
        this._isBusy = true;
        const found = await this.search(text).catch(() => null);
        if (search !== this.#searches) return;
        this._found = found;
        this._isBusy = false;
    }
}

customElements.define('media-library-files', ExistingFiles);
