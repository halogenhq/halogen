// @vitest-environment jsdom
import { cleanup } from '@/test/draw';
import { afterEach, describe, it } from 'vitest';
import { h } from 'vue';
import BareTagsInputField from '@/components/fields/tags-input.vue';
import { base, controlled, framed } from '@/test/fields';
import { checkCombobox } from '@/test/combobox';

const TagsInputField = framed(BareTagsInputField);

afterEach(cleanup);

describe('TagsInputField as a combobox', () => {
    it('builds the tags input with suggestions', async () => {
        controlled([], (props) =>
            h(TagsInputField, { component: { ...base, label: 'Tags', suggestions: ['rust', 'laravel'] }, ...props }),
        );
        await checkCombobox();
    });

    it('builds the tags input without suggestions', async () => {
        controlled(['rust'], (props) => h(TagsInputField, { component: { ...base, label: 'Tags' }, ...props }));
        await checkCombobox();
    });
});
