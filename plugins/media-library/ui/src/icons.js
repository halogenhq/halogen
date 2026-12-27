import { html } from 'lit';
import { unsafeHTML } from 'lit/directives/unsafe-html.js';

// `drawing` is one that `lucide-static` exports.
export function icon(drawing, size = 'size-4') {
    return html`<span class="flex shrink-0 ${size} *:size-full" aria-hidden="true">${unsafeHTML(drawing)}</span>`;
}
