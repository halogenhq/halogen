import { h, type Component, type FunctionalComponent } from 'vue';

const commits: string[] = [];

// `Part`, which adds its name to the commits as it renders. A test mocks the part's module with it.
export function counted<P extends object>(Part: Component, nameOf: (props: P) => string): FunctionalComponent {
    const Counted: FunctionalComponent = (_, { attrs, slots }) => {
        const commit = () => commits.push(nameOf(attrs as P));
        return h(Part, { ...attrs, onVnodeMounted: commit, onVnodeUpdated: commit }, slots);
    };
    Counted.inheritAttrs = false;
    return Counted;
}

// The parts that rendered since it was last asked, each once.
export function takeCommits() {
    return [...new Set(commits.splice(0))].sort();
}
