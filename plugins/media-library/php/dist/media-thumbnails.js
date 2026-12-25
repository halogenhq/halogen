import { icon } from './icons.js';

// The `MediaThumbnails` column's and entry's component, a custom element that every renderer hosts: a record's media of
// one collection as thumbnails, each named by its media's name. A media without one shows a file's icon.

/**
 * @typedef {import('../resources/js/halogen/media-thumbnails.schema').MediaThumbnailsValue} Value
 */
class MediaThumbnails extends HTMLElement {
    /** @type {Value | null} */
    #value = null;
    /** @type {HTMLDivElement | undefined} */
    #row;

    /** @param {Value | null} value */
    set value(value) {
        this.#value = value;
        this.#render();
    }

    get value() {
        return this.#value;
    }

    connectedCallback() {
        if (!this.#row) {
            this.#row = this.appendChild(document.createElement('div'));
            // As wide as its thumbnails, so that a list's column holds them on one line, and wrapped within a page's width.
            this.#row.className = 'flex w-max max-w-full flex-wrap items-center gap-1';
        }
        this.#render();
    }

    #render() {
        if (!this.#row) return;
        this.#row.replaceChildren(
            ...(this.#value ?? []).map(({ url, name }) => {
                if (url) {
                    const image = document.createElement('img');
                    image.className = 'size-10 shrink-0 rounded-md bg-muted object-cover';
                    image.src = url;
                    image.alt = name;
                    image.loading = 'lazy';
                    image.decoding = 'async';
                    return image;
                }
                const placeholder = document.createElement('span');
                placeholder.className =
                    'flex size-10 shrink-0 items-center justify-center rounded-md bg-muted text-muted-foreground';
                placeholder.setAttribute('role', 'img');
                placeholder.setAttribute('aria-label', name);
                placeholder.append(icon('file', 'size-5'));
                return placeholder;
            }),
        );
    }
}

customElements.define('media-library-thumbnails', MediaThumbnails);
