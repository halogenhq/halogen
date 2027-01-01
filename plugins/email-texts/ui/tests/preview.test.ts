// @vitest-environment jsdom
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { documentOf, filledHtml, filledText } from '../src/filled.js';
import '../src/email-texts-preview.js';
import { hostForm, props, tag, value } from './fixtures';

type Preview = HTMLElement & Record<'props' | 'value' | 'component' | 'form', unknown>;

beforeEach(() => void vi.useFakeTimers());
afterEach(() => {
    vi.useRealTimers();
    document.body.replaceChildren();
    document.head.replaceChildren();
});

function shown(form?: ReturnType<typeof hostForm>) {
    const preview = document.createElement('email-texts-preview') as Preview;
    Object.assign(preview, { props, value, component: { label: 'Preview' }, form });
    document.body.append(preview);
    return preview;
}

const frame = (preview: Preview) => preview.querySelector('iframe')!;

test('a subject reads the values, one line long, and keeps a tag without one', () => {
    expect(filledText('Hi {{first_name}},\n {{ nickname }}', value.values)).toBe('Hi Ada & <Co>, {{ nickname }}');
    expect(filledText('{{ constructor }} {{ confirm_button }}', value.values)).toBe(
        '{{ constructor }} {{ confirm_button }}',
    );
});

test('a body escapes text, and a tag of HTML takes the place of a paragraph that holds it alone', () => {
    expect(filledHtml(`<p>Hi ${tag('first_name')}</p>`, value.values)).toBe('<p>Hi Ada &amp; &lt;Co&gt;</p>');
    expect(filledHtml(`<p>${tag('confirm_button')}</p>`, value.values)).toMatch(/^<table role="presentation">/);
    expect(filledHtml(`<p>${tag('nickname')}</p>`, value.values)).toBe('<p>{{ nickname }}</p>');
});

test('the document takes the draft as it is, whatever it holds', () => {
    const drawn = documentOf(value.frame, {
        subject: '$& "<b>"',
        body: '<p>$1 costs $&</p>',
        subjectSlot: props.subjectSlot,
        bodySlot: props.bodySlot,
        nonce: 'n0',
    });
    expect(drawn).toContain('<h1>$&amp; &quot;&lt;b&gt;&quot;</h1><p>$1 costs $&</p>');
    expect(drawn).toContain('<head><base target="_blank"><style nonce="n0">');
});

test('the frame is a sandbox that runs nothing', () => {
    expect(frame(shown()).getAttribute('sandbox')).toBe('');
});

test('the preview follows the open form, and stops as it goes', () => {
    const form = hostForm({ subject: 'One', body: '<p>One</p>' });
    const preview = shown(form);
    expect(frame(preview).srcdoc).toContain('<p>One</p>');
    form.set('body', '<p>Two</p>');
    form.set('subject', 'Two');
    vi.runAllTimers();
    expect(frame(preview).srcdoc).toContain('<h1>Two</h1><p>Two</p>');
    preview.remove();
    expect(form.listeners.size).toBe(0);
});

test('the buttons change the width and keep it as the text is saved', () => {
    const preview = shown();
    const [desktop, phone] = preview.querySelectorAll('button');
    phone.click();
    expect(frame(preview).dataset.width).toBe('phone');
    expect([desktop, phone].map((button) => button.getAttribute('aria-pressed'))).toEqual(['false', 'true']);
    preview.value = { ...value, subject: 'Saved' };
    expect(frame(preview).dataset.width).toBe('phone');
});
