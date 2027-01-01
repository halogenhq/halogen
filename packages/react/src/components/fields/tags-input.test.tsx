// @vitest-environment jsdom
import { cleanup } from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, describe, it } from 'vitest';
import { TagsInputField as BareTagsInputField } from '@/components/fields/tags-input';
import { base, controlled, framed } from '@/test/fields';
import { checkCombobox } from '@/test/combobox';

const TagsInputField = framed((props: Omit<ComponentProps<typeof BareTagsInputField>, 'optionsUrl' | 'path'>) => (
    <BareTagsInputField {...props} optionsUrl="/admin/posts" path="title" />
));

afterEach(cleanup);

describe('TagsInputField as a combobox', () => {
    it('builds the tags input with suggestions', async () => {
        controlled([], (props) => (
            <TagsInputField component={{ ...base, label: 'Tags', suggestions: ['rust', 'laravel'] }} {...props} />
        ));
        await checkCombobox();
    });

    it('builds the tags input without suggestions', async () => {
        controlled(['rust'], (props) => <TagsInputField component={{ ...base, label: 'Tags' }} {...props} />);
        await checkCombobox();
    });
});
