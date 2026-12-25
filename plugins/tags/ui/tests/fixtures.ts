// The field's words as the servers send them.
export const labels = {
    remove: 'Remove :name',
    create: 'Create “:name”',
    empty: 'No tags match.',
};

export const topics = [
    { id: 1, name: 'Rust' },
    { id: 2, name: 'WebAssembly' },
];

export function topicsField() {
    return {
        component: 'SpatieTagsInput',
        custom: 'field' as const,
        name: 'topics',
        label: 'Topics',
        required: false,
        props: { labels },
    };
}

// The field's options route over a type of three topics, which searches their names as the server does.
export const options = {
    search: async (search: string) =>
        [
            { value: '1', label: 'Rust' },
            { value: '2', label: 'WebAssembly' },
            { value: '3', label: 'Rust embedded' },
        ].filter((option) => option.label.toLowerCase().includes(search.toLowerCase())),
    labels: async () => [],
};
