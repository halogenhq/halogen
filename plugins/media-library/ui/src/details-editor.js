import { html, LitElement, nothing } from 'lit';
import { live } from 'lit/directives/live.js';
import { ChevronLeft, ChevronRight } from 'lucide-static';
import { icon } from './icons.js';
import { BUTTON, dialog, OUTLINE, PRIMARY, thumbnail } from './parts.js';
import { textFields } from './text-fields.js';

/**
 * The window of a media's name and texts, which goes on to the field's others. It says `describe` with the ones that the
 * user changed, and `close` once it is closed.
 * @typedef {import('./text-fields.js').Texts} Texts
 * @typedef {{ entry: import('./media-list.js').Entry, name: string, texts: Texts }} Draft
 * @typedef {Draft & { picture?: string, fields: import('./text-fields.js').Field[] }} Item
 */
class DetailsEditor extends LitElement {
    static properties = {
        dialogId: { attribute: false },
        items: { attribute: false },
        at: { attribute: false },
        languages: { attribute: false },
        t: { attribute: false },
        _drafts: { state: true },
        _status: { state: true },
    };

    constructor() {
        super();
        this.dialogId = '';
        /** @type {Item[]} */
        this.items = [];
        this.at = 0;
        /** @type {import('./text-fields.js').Language[]} */
        this.languages = [];
        /** @type {import('./words.js').Translate} */
        this.t = (key) => key;
        /** @type {Draft[]} */
        this._drafts = [];
        this._status = '';
    }

    createRenderRoot() {
        return this;
    }

    willUpdate() {
        if (!this.hasUpdated) this._drafts = this.items.map(({ entry, name, texts }) => ({ entry, name, texts }));
    }

    firstUpdated() {
        this.querySelector('dialog')?.showModal();
    }

    render() {
        const { dialogId, items, at, t } = this;
        const draft = this._drafts[at];
        const count = items.length;
        // Not the one that the user types, which a screen reader would hear at each letter.
        const name = items[at].name || draft.entry.label;
        return dialog({
            id: dialogId,
            title: t('details', { name }),
            close: t('close'),
            size: 'sm:max-w-2xl!',
            // A click beside the window would drop what the user typed.
            closedby: 'closerequest',
            onEnter: () => this.#finish(),
            onClose: () => this.dispatchEvent(new Event('close')),
            content: html`
                ${
                    count > 1
                        ? html`<p class="text-xs text-muted-foreground" role="status">
                              ${this._status || t('detailsPlace', { name, position: at + 1, count })}
                          </p>`
                        : nothing
                }
                <div
                    data-scroll
                    class="-mx-4 grid max-h-[65dvh] content-start gap-4 overflow-y-auto overscroll-contain px-4 py-1 sm:grid-cols-[14rem_minmax(0,1fr)]"
                >
                    <div class="flex items-start justify-center">
                        ${
                            items[at].picture
                                ? html`<img
                                      class="max-h-40 max-w-full rounded-md bg-muted object-contain sm:max-h-64"
                                      alt=""
                                      src=${items[at].picture}
                                  />`
                                : thumbnail(undefined, 'size-20')
                        }
                    </div>
                    <div class="flex min-w-0 flex-col gap-4">
                        <div class="flex flex-col gap-2">
                            <label for="${dialogId}-name" class="text-sm leading-snug font-medium"
                                >${t('detailsName')}</label
                            >
                            <input
                                type="text"
                                autocomplete="off"
                                autofocus
                                id="${dialogId}-name"
                                class="halogen-input"
                                maxlength="255"
                                .value=${live(draft.name)}
                                @input=${(event) => this.#change({ name: event.target.value })}
                            />
                        </div>
                        ${textFields({
                            id: dialogId,
                            fields: items[at].fields,
                            texts: draft.texts,
                            languages: this.languages,
                            t,
                            after: (field) => this.#forAll(field),
                            onChange: (change) => this.#change({ texts: change(this._drafts[this.at].texts) }),
                        })}
                    </div>
                </div>
            `,
            footer: html`
                ${
                    count > 1
                        ? [
                              this.#step('previous', 'detailsPrevious', ChevronLeft, -1, at === 0),
                              this.#step('next', 'detailsNext', ChevronRight, 1, at === count - 1),
                          ]
                        : nothing
                }
                <button type="button" class="${BUTTON} ${OUTLINE} ms-auto" @click=${this.#close}>
                    ${t('detailsCancel')}
                </button>
                <button type="button" class="${BUTTON} ${PRIMARY}" @click=${this.#finish}>${t('detailsDone')}</button>
            `,
        });
    }

    #step(action, label, drawing, by, isEnd) {
        return html`
            <button
                type="button"
                class="${BUTTON} ${OUTLINE}"
                data-action=${action}
                aria-label=${this.t(label)}
                title=${this.t(label)}
                ?disabled=${isEnd}
                @click=${() => this.#go(by)}
            >
                ${icon(drawing, 'size-4 rtl:-scale-x-100')}
            </button>
        `;
    }

    // An alternative text says what one image shows, so it is never another's.
    /** @param {import('./text-fields.js').Field} field */
    #forAll(field) {
        const count = this.#taking(field).length;
        if (field.decorative || field.isLocked || count < 2) return nothing;
        return html`
            <button
                type="button"
                class="${BUTTON} ${OUTLINE} self-start"
                aria-describedby=${`${this.dialogId}-all-${field.key}`}
                @click=${() => this.#useForAll(field)}
            >
                ${this.t('detailsForAll', { count })}
            </button>
            <span id=${`${this.dialogId}-all-${field.key}`} hidden>${field.label}</span>
        `;
    }

    // The files whose text the user may edit.
    #taking({ key }) {
        return this.items.filter(({ fields }) => fields.some((field) => field.key === key && !field.isLocked));
    }

    /** @param {import('./text-fields.js').Field} field */
    #useForAll(field) {
        const { key, label } = field;
        const text = this._drafts[this.at].texts.properties[key];
        const taking = this.#taking(field).map(({ entry }) => entry);
        this._drafts = this._drafts.map((draft) =>
            taking.includes(draft.entry)
                ? {
                      ...draft,
                      texts: { ...draft.texts, properties: { ...draft.texts.properties, [key]: text } },
                  }
                : draft,
        );
        this._status = this.t('detailsUsedForAll', { property: label, count: taking.length });
    }

    /** @param {Partial<Draft>} values */
    #change(values) {
        this._status = '';
        this._drafts = this._drafts.with(this.at, { ...this._drafts[this.at], ...values });
    }

    async #go(by) {
        this.at += by;
        this._status = '';
        await this.updateComplete;
        /** @type {HTMLElement} */ (this.querySelector('[data-scroll]')).scrollTop = 0;
        const [pressed, other] = by < 0 ? ['previous', 'next'] : ['next', 'previous'];
        /** @param {string} action @returns {HTMLButtonElement | null} */
        const button = (action) => this.querySelector(`[data-action=${action}]`);
        if (button(pressed)?.disabled) button(other)?.focus();
    }

    #close() {
        this.querySelector('dialog')?.close();
    }

    #finish() {
        const changed = this._drafts.filter(({ name, texts }, place) => {
            const item = this.items[place];
            return name !== item.name || JSON.stringify(texts) !== JSON.stringify(item.texts);
        });
        this.dispatchEvent(new CustomEvent('describe', { detail: changed }));
        this.#close();
    }
}

customElements.define('media-library-details', DetailsEditor);
