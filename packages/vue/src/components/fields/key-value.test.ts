// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { cleanup } from '@/test/draw';
import { afterEach, describe, expect, it } from 'vitest';
import { h } from 'vue';
import BareKeyValueField from '@/components/fields/key-value.vue';
import { base, classes, field, framed } from '@/test/fields';

const KeyValueField = framed(BareKeyValueField, { group: true });

afterEach(cleanup);

describe("a field's control takes the density's height", () => {
    it("as a key and a value, with the row's delete button as square", () => {
        field({ venue: 'Hall A' }, (props) => h(KeyValueField, { component: base, ...props }));
        expect(classes(screen.getByLabelText('Key 1'))).toContain('h-8');
        expect(classes(screen.getByLabelText('Value 1'))).toContain('h-8');
        expect(classes(screen.getByRole('button', { name: 'Delete row 1' }))).toContain('size-8');
    });
});
