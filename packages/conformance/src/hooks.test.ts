// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { hookProblems } from './hooks';

function markup(html: string): HTMLElement {
    const root = document.createElement('div');
    root.innerHTML = html;
    return root;
}

describe('hookProblems', () => {
    it('passes the frozen hooks with the values and the states that they take', () => {
        const root = markup(`
            <nav data-halogen-navigation><a data-halogen-navigation-item data-halogen-state="active">Posts</a></nav>
            <button data-halogen-button="solid" data-halogen-color="custom:teal">Save</button>
            <div data-halogen-field="TextInput" data-halogen-state="invalid"></div>
            <span data-halogen-chart-labels>Dec 3</span>
        `);
        expect(hookProblems(root)).toEqual([]);
    });

    it("flags an attribute that isn't a hook, a value or a state that its hook doesn't take, and a stray state", () => {
        const root = markup(`
            <div data-halogen-panel></div>
            <button data-halogen-button="primary">Save</button>
            <span data-halogen-color="teal"></span>
            <div data-halogen-card="wide"></div>
            <a data-halogen-navigation-item data-halogen-state="open">Posts</a>
            <span data-halogen-badge data-halogen-state="active">New</span>
        `);
        expect(hookProblems(root)).toEqual([
            "<div data-halogen-panel>: data-halogen-panel isn't a frozen hook",
            '<button data-halogen-button="primary">: data-halogen-button takes solid, outline, ghost, link, icon, badge, not "primary"',
            '<span data-halogen-color="teal">: data-halogen-color takes a schema color, not "teal"',
            '<div data-halogen-card="wide">: data-halogen-card marks its part by its presence, and takes no value',
            '<a data-halogen-navigation-item data-halogen-state="open">: data-halogen-state is one of active, inactive, not "open"',
            '<span data-halogen-badge data-halogen-state="active">: data-halogen-state is on no part that has states',
        ]);
    });
});
