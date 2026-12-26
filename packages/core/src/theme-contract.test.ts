import { describe, expect, it } from 'vitest';
import themeContract from '../css/theme-contract.json';
import { declarations, stylesheet } from '../test/stylesheet';
import { CSS_HOOKS, HOOK_STATE } from './css-hooks';

const FONTS = ['--font-sans', '--font-mono', '--font-serif'];
// The page computes these from the sticky bars and the side panel it has, and a theme that set them would hide focus
// or a toast under one.
const COMPUTED = [
    '--sticky-offset',
    '--sticky-offset-bottom',
    '--toast-offset-bottom',
    '--side-panel-inset',
    '--toast-offset-end',
    '--toast-max-width',
];
// A theme sets these with the card, muted and accent that they come from.
const DERIVED = ['--card-muted', '--card-raised'];
// An editor shares these with its placeholder alone.
const SHARED = ['--editor-min-height', '--code-editor-min-height'];

const css = await stylesheet();
const declared = [':root', '.dark', "[data-halogen-density='comfortable']", "[data-halogen-density='compact']"]
    .flatMap((selector) => [...declarations(css, selector).keys()])
    .filter((name) => name.startsWith('--') && ![...COMPUTED, ...DERIVED, ...SHARED].includes(name));
const contract = themeContract['3'];

describe('the theme contract', () => {
    it('freezes every token that core declares, and the families that the panel may replace', () => {
        expect([...contract.tokens].sort()).toEqual([...new Set([...FONTS, ...declared])].sort());
    });

    it('freezes every CSS hook, with the state that a hook gives its part', () => {
        expect([...contract.hooks].sort()).toEqual([...Object.keys(CSS_HOOKS), HOOK_STATE].sort());
    });
});
