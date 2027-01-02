import { expect, it } from 'vitest';
import { widgetError } from './widget-error';

it("is what a widget's prop holds in place of its data", () => {
    expect(widgetError({ widgetError: 'no such column: views' })).toBe('no such column: views');
    expect(widgetError({ stats: [] })).toBeUndefined();
    expect(widgetError(undefined)).toBeUndefined();
});
