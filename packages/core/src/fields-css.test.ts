import { readFileSync } from 'node:fs';
import { compile } from 'tailwindcss';
import { expect, it } from 'vitest';

async function built(candidate: string) {
    const theme = readFileSync(new URL(import.meta.resolve('tailwindcss/theme.css')), 'utf8');
    const preset = readFileSync(new URL('../css/preset.css', import.meta.url), 'utf8').replaceAll(/^@import .*$/gm, '');
    const fields = readFileSync(new URL('../css/patterns/fields.css', import.meta.url), 'utf8');
    return (await compile(`${theme}\n${preset}\n${fields}\n@tailwind utilities;`)).build([candidate]);
}

it("puts an inline label's heading and control in three columns once the field's grid is sm wide", async () => {
    const css = await built('inline-label');
    expect(css).toContain('@container (width >= 24rem)');
    expect(css).toContain(".inline-label > [role='group']:not([data-orientation='horizontal'])");
    expect(css).toContain('grid-template-columns: repeat(3, minmax(0, 1fr));');
    expect(css).toContain('grid-template-columns: subgrid;');
    // The control's rule leaves the heading out, which keeps the first column.
    expect(css).toContain(':not([popover], :first-child)');
});

it("draws the rich editor's sections, columns and carets", async () => {
    const css = await built('editor-content');
    expect(css).toContain(".editor-content [data-type='details'] > button");
    expect(css).toContain("content: '▸';");
    expect(css).toContain(".editor-content [data-type='details'].is-open > button");
    expect(css).toContain('border-style: dashed;');
    expect(css).toContain('.editor-content .collaboration-caret-label');
});

it("draws a time's rings on its group, since its segments take the focus in turn", async () => {
    const css = await built('time-segments');
    const group = css.slice(css.indexOf('.time-segments {'));
    expect(group).toContain('&:focus-within {');
    expect(group).toContain("&[aria-invalid='true'] {");
    expect(group).toContain("& [data-slot='time-input-segment']:not([data-type='literal'])");
    expect(css).toContain('field-sizing: content;');
    expect(css).toContain('--tw-numeric-spacing: tabular-nums;');
});

it("rings a fused group's own controls when a hint or a helper text shares its row", async () => {
    const theme = readFileSync(new URL(import.meta.resolve('tailwindcss/theme.css')), 'utf8');
    const preset = readFileSync(new URL('../css/preset.css', import.meta.url), 'utf8').replaceAll(/^@import .*$/gm, '');
    const group = readFileSync(new URL('../css/patterns/fused-group.css', import.meta.url), 'utf8');
    const css = (await compile(`${theme}\n${preset}\n${group}\n@tailwind utilities;`)).build(['fused-group']);
    expect(css).toContain("[data-slot='grid']:not(:has([data-field-note])):has(:focus-visible)");
    expect(css).toContain("[data-slot='grid']:not(:has([data-field-note])):has([aria-invalid='true'])");
});
