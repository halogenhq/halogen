// Fills a draft's tags with the sample's values, as the server fills the email that goes out.

/**
 * @typedef {import('../resources/js/halogen/email-texts-preview.schema').TagPreview} TagPreview
 * @param {Record<string, TagPreview>} values
 * @returns {TagPreview | undefined}
 */
const valueOf = (values, name) => (Object.hasOwn(values, name) ? values[name] : undefined);

// A tag of plain text, as the text input writes it: `{{ name }}`.
export function filledText(text, values) {
    return text
        .replace(/\{\{ *([^{}]*[^{} ]) *\}\}/g, (tag, name) => valueOf(values, name)?.text ?? tag)
        .replace(/\s+/g, ' ')
        .trim();
}

// A tag of the rich editor, an element. The parsed document is never shown, so nothing in it runs or loads.
export function filledHtml(html, values) {
    const page = new DOMParser().parseFromString(html, 'text/html');
    for (const tag of page.querySelectorAll('span[data-type="mergeTag"]')) {
        const name = tag.getAttribute('data-id') ?? '';
        const value = valueOf(values, name);
        if (value?.html === undefined) {
            tag.replaceWith(value?.text ?? `{{ ${name} }}`);
            continue;
        }
        const filled = page.createElement('template');
        filled.innerHTML = value.html;
        // A paragraph holds no table, which a button is, so one that holds the tag alone gives way to it.
        const isAlone = tag.parentElement?.localName === 'p' && tag.parentElement.childNodes.length === 1;
        (isAlone ? tag.parentElement : tag).replaceWith(filled.content);
    }
    return page.body.innerHTML;
}

const escaped = (text) => {
    const element = document.createElement('div');
    element.textContent = text;
    return element.innerHTML.replaceAll('"', '&quot;');
};

// The email's document around the draft. Its links open nowhere, and its styles carry the page's nonce, which the
// frame's policy, the panel's own, asks for.
export function documentOf(frame, { subject, body, subjectSlot, bodySlot, nonce }) {
    const filled = frame
        .replaceAll(bodySlot, () => body)
        .replaceAll(subjectSlot, () => escaped(subject))
        .replace(/<head[^>]*>/i, (head) => `${head}<base target="_blank">`);
    return nonce ? filled.replace(/<style(?=[\s>])/gi, () => `<style nonce="${nonce}"`) : filled;
}
